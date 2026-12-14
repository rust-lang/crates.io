use crate::utils::{LEGACY, MANIFEST, STRICT, describe_result};
use claims::{assert_err, assert_ok};
use crates_io_tarball::{TarballBuilder, process_tarball};
use insta::assert_snapshot;

#[tokio::test]
async fn test_gnu_long_name() {
    let long_path = format!("foo-0.0.1/{}", "a".repeat(100));
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file(&long_path, b"")
        .build();

    assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
}

/// Old versions of the `tar` crate wrote GNU long name payloads without a
/// NUL terminator. Only legacy mode accepts them.
#[tokio::test]
async fn test_gnu_long_name_without_nul() {
    let bin_name = "a".repeat(100);
    let long_path = format!("foo-0.0.1/src/bin/{bin_name}.rs");
    let mut builder = TarballBuilder::new().add_file("foo-0.0.1/Cargo.toml", MANIFEST);

    let mut header = tar::Header::new_gnu();
    header.set_path("././@LongLink").unwrap();
    header.set_entry_type(tar::EntryType::GNULongName);
    header.set_size(long_path.len() as u64);
    header.set_cksum();
    builder
        .as_mut()
        .append(&header, long_path.as_bytes())
        .unwrap();

    // The member header holds the first 100 bytes of the name.
    let mut header = tar::Header::new_gnu();
    header
        .as_old_mut()
        .name
        .copy_from_slice(&long_path.as_bytes()[..100]);
    header.set_size(0);
    header.set_cksum();
    builder.as_mut().append(&header, &[][..]).unwrap();

    let tarball = builder.build();
    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 1024: malformed GNU LongName metadata payload: value is not NUL-terminated");

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);

    // Target discovery only finds the binary if the full long name was used.
    let bin = &tarball_info.manifest.bin;
    assert_eq!(bin.len(), 1);
    assert_eq!(bin[0].name.as_deref(), Some(bin_name.as_str()));
}

#[tokio::test]
async fn test_ustar_headers() {
    let tarball = TarballBuilder::new()
        .add_file_with_header(tar::Header::new_ustar(), "foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file_with_header(tar::Header::new_ustar(), "foo-0.0.1/src/lib.rs", b"")
        .build();

    assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
}

#[tokio::test]
async fn test_mixed_header_formats() {
    let tarball = TarballBuilder::new()
        .add_file_with_header(tar::Header::new_ustar(), "foo-0.0.1/src/lib.rs", b"")
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 512: archive format changed from Pax to Gnu");

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 512: archive format changed from Pax to Gnu");
}

#[tokio::test]
async fn test_old_headers() {
    let tarball = TarballBuilder::new()
        .add_file_with_header(tar::Header::new_old(), "foo-0.0.1/Cargo.toml", MANIFEST)
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 0: invalid tar identity: found [0, 0, 0, 0, 0, 0, 0, 0]");

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 0: invalid tar identity: found [0, 0, 0, 0, 0, 0, 0, 0]");
}

#[tokio::test]
async fn test_base256_ustar_fields() {
    fn tarball_with_base256_field(field: &str) -> Vec<u8> {
        let mut header = tar::Header::new_ustar();
        header.set_path("foo-0.0.1/src/lib.rs").unwrap();
        header.set_size(0);

        let ustar = header.as_ustar_mut().unwrap();
        let bytes: &mut [u8] = match field {
            "mode" => &mut ustar.mode,
            "uid" => &mut ustar.uid,
            "gid" => &mut ustar.gid,
            "size" => &mut ustar.size,
            "mtime" => &mut ustar.mtime,
            _ => unreachable!(),
        };
        // The GNU base-256 encoding of zero.
        bytes.fill(0);
        bytes[0] = 0x80;
        header.set_cksum();

        let mut builder = TarballBuilder::new();
        builder.as_mut().append(&header, &[][..]).unwrap();
        builder
            .add_file_with_header(tar::Header::new_ustar(), "foo-0.0.1/Cargo.toml", MANIFEST)
            .build()
    }

    let mut results = String::new();
    for field in ["mode", "uid", "gid", "size", "mtime"] {
        let tarball = tarball_with_base256_field(field);

        let result = process_tarball("foo-0.0.1", &*tarball, STRICT).await;
        results.push_str(&format!("{field} (strict): {}\n", describe_result(result)));

        let result = process_tarball("foo-0.0.1", &*tarball, LEGACY).await;
        results.push_str(&format!("{field} (legacy): {}\n", describe_result(result)));
    }
    assert_snapshot!(results, @"
    mode (strict): uploaded tarball is invalid: at byte 0: invalid tar mode field: found [128, 0, 0, 0, 0, 0, 0, 0]
    mode (legacy): uploaded tarball is invalid: at byte 0: invalid tar mode field: found [128, 0, 0, 0, 0, 0, 0, 0]
    uid (strict): uploaded tarball is invalid: at byte 0: invalid tar uid field: found [128, 0, 0, 0, 0, 0, 0, 0]
    uid (legacy): ok
    gid (strict): uploaded tarball is invalid: at byte 0: invalid tar gid field: found [128, 0, 0, 0, 0, 0, 0, 0]
    gid (legacy): ok
    size (strict): uploaded tarball is invalid: at byte 0: invalid tar size field: found [128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    size (legacy): uploaded tarball is invalid: at byte 0: invalid tar size field: found [128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    mtime (strict): uploaded tarball is invalid: at byte 0: invalid tar mtime field: found [128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    mtime (legacy): uploaded tarball is invalid: at byte 0: invalid tar mtime field: found [128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    ");

    // GNU headers support base-256 numbers, which the `tar` crate uses for
    // IDs that do not fit into seven octal digits.
    let mut header = tar::Header::new_gnu();
    header.set_uid(0x4080_2a6e);
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file_with_header(header, "foo-0.0.1/src/lib.rs", b"")
        .build();

    assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
}

#[tokio::test]
async fn test_pax_vendor_extensions() {
    let tarball_with_pax_keyword = |keyword| {
        TarballBuilder::ustar()
            .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
            .add_pax_extensions([(keyword, b"value".as_slice())])
            .add_file("foo-0.0.1/src/lib.rs", b"")
            .build()
    };

    let tarball = tarball_with_pax_keyword("LIBARCHIVE.xattr.com.apple.provenance");
    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 1024: decode policy rejected input: pax vendor extension LIBARCHIVE.xattr.com.apple.provenance is not allowed");
    assert_ok!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);

    // Standard keywords and the `realtime` and `security` namespaces are
    // not vendor extensions.
    for keyword in ["comment", "realtime.attribute", "security.attribute"] {
        let tarball = tarball_with_pax_keyword(keyword);
        assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    }
}

#[tokio::test]
async fn test_unknown_pax_keyword() {
    let tarball = TarballBuilder::ustar()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_pax_extensions([("foo", b"value".as_slice())])
        .add_file("foo-0.0.1/src/lib.rs", b"")
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @r#"uploaded tarball is invalid: at byte 1024: invalid or unknown pax keyword "foo""#);

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
    assert_snapshot!(err, @r#"uploaded tarball is invalid: at byte 1024: invalid or unknown pax keyword "foo""#);
}

#[tokio::test]
async fn test_global_pax_header() {
    let mut builder = TarballBuilder::new();

    let records = b"17 comment=hello\n";
    let mut header = tar::Header::new_ustar();
    header.set_path("pax_global_header").unwrap();
    header.set_entry_type(tar::EntryType::XGlobalHeader);
    header.set_size(records.len() as u64);
    header.set_cksum();
    builder.as_mut().append(&header, &records[..]).unwrap();

    let tarball = builder
        .add_file_with_header(tar::Header::new_ustar(), "foo-0.0.1/Cargo.toml", MANIFEST)
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 0: global pax extension payload total 17 exceeds configured limit 0");

    assert_ok!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
}

#[tokio::test]
async fn test_trailing_global_pax_header() {
    let mut builder = TarballBuilder::ustar()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file("foo-0.0.1/src/lib.rs", b"");

    let records = b"17 comment=hello\n";
    let mut header = tar::Header::new_ustar();
    header.set_path("foo-0.0.1/hidden/metadata").unwrap();
    header.set_entry_type(tar::EntryType::XGlobalHeader);
    header.set_size(records.len() as u64);
    header.set_cksum();
    builder.as_mut().append(&header, &records[..]).unwrap();

    let tarball = builder.build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 1536: global pax extension payload total 17 exceeds configured limit 0");

    assert_ok!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
}

/// `tar` versions before 0.4.46 apply a pax `size` to a following GNU
/// extension header instead of the file after it (GHSA-3pv8-6f4r-ffg2). Cargo
/// versions that use them would read different entries than this crate does.
#[tokio::test]
async fn test_pax_header_before_gnu_extension() {
    use tar::{EntryType, Header};

    fn tarball_with_header_sequence(
        mut pax_header: Header,
        mut extension_header: Header,
        extension_type: EntryType,
    ) -> Vec<u8> {
        let mut builder = TarballBuilder::new();

        let records = b"13 size=1024\n";
        pax_header.set_path("pax_header").unwrap();
        pax_header.set_entry_type(EntryType::XHeader);
        pax_header.set_size(records.len() as u64);
        pax_header.set_cksum();
        builder.as_mut().append(&pax_header, &records[..]).unwrap();

        extension_header.set_path("././@LongLink").unwrap();
        extension_header.set_entry_type(extension_type);
        extension_header.set_size(0);
        extension_header.set_cksum();
        builder.as_mut().append(&extension_header, &[][..]).unwrap();

        builder
            .add_file("foo-0.0.1/src/lib.rs", &[b'a'; 1024])
            .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
            .build()
    }

    let ustar = Header::new_ustar;
    let gnu = Header::new_gnu;
    let long_name = EntryType::GNULongName;
    let long_link = EntryType::GNULongLink;
    let cases = [
        ("ustar pax, ustar long name", ustar(), ustar(), long_name),
        ("ustar pax, ustar long link", ustar(), ustar(), long_link),
        ("ustar pax, gnu long name", ustar(), gnu(), long_name),
        ("ustar pax, gnu long link", ustar(), gnu(), long_link),
        ("gnu pax, gnu long link", gnu(), gnu(), long_link),
    ];

    let mut results = String::new();
    for (name, pax_header, extension_header, extension_type) in cases {
        let tarball = tarball_with_header_sequence(pax_header, extension_header, extension_type);

        let result = process_tarball("foo-0.0.1", &*tarball, STRICT).await;
        results.push_str(&format!("{name} (strict): {}\n", describe_result(result)));

        let result = process_tarball("foo-0.0.1", &*tarball, LEGACY).await;
        results.push_str(&format!("{name} (legacy): {}\n", describe_result(result)));
    }
    assert_snapshot!(results, @"
    ustar pax, ustar long name (strict): uploaded tarball is invalid: at byte 1024: unsupported tar typeflag 76
    ustar pax, ustar long name (legacy): uploaded tarball is invalid: at byte 1024: unsupported tar typeflag 76
    ustar pax, ustar long link (strict): uploaded tarball is invalid: at byte 1024: unsupported tar typeflag 75
    ustar pax, ustar long link (legacy): uploaded tarball is invalid: at byte 1024: unsupported tar typeflag 75
    ustar pax, gnu long name (strict): uploaded tarball is invalid: at byte 1024: archive format changed from Pax to Gnu
    ustar pax, gnu long name (legacy): uploaded tarball is invalid: at byte 1024: archive format changed from Pax to Gnu
    ustar pax, gnu long link (strict): uploaded tarball is invalid: at byte 1024: archive format changed from Pax to Gnu
    ustar pax, gnu long link (legacy): uploaded tarball is invalid: at byte 1024: archive format changed from Pax to Gnu
    gnu pax, gnu long link (strict): uploaded tarball is invalid: at byte 0: unsupported tar typeflag 120
    gnu pax, gnu long link (legacy): uploaded tarball is invalid: at byte 0: unsupported tar typeflag 120
    ");
}

#[tokio::test]
async fn test_size_malformed() {
    // There are two cases here: one where the size value is invalid UTF-8,
    // and another where it's just not a number.
    //
    // We have to build this with the regular `tar` crate.

    let tarball = TarballBuilder::ustar()
        .add_pax_extensions([("size", b"\xff\xfe".as_slice())])
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 0: pax records contain invalid UTF-8 text");

    let tarball = TarballBuilder::ustar()
        .add_pax_extensions([("size", b"not-a-valid-number".as_slice())])
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @r#"uploaded tarball is invalid: at byte 0: invalid pax size value: "not-a-valid-number""#);
}

#[tokio::test]
async fn test_size_mismatch() {
    // Build up a tarball with a mismatch between its pax and tar header
    // sizes.
    let tarball = TarballBuilder::ustar()
        // Set the pax size to a larger value.
        .add_pax_extensions([("size", "2048".as_bytes())])
        // Add the real content, which is less than a single tar block (512
        // bytes).
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        // Add a symlink in the overlap.
        .add_symlink("smuggled", "/etc/issue")
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 1024: decode policy rejected input: pax size 2048 does not match header size 41");
}

#[tokio::test]
async fn test_size_mismatch_with_larger_header_size() {
    let manifest_size = MANIFEST.len().to_string();
    let mut builder =
        TarballBuilder::ustar().add_pax_extensions([("size", manifest_size.as_bytes())]);

    let mut header = tar::Header::new_ustar();
    header.set_path("foo-0.0.1/Cargo.toml").unwrap();
    header.set_size(1024);
    header.set_cksum();
    builder.as_mut().append(&header, MANIFEST).unwrap();
    let tarball = builder.build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 1024: decode policy rejected input: pax size 41 does not match header size 1024");
}

/// The reader skips the unread payload of the first file in more than one
/// chunk before it reads the header of the manifest.
#[tokio::test]
async fn test_pax_size_after_large_payload() {
    let payload = vec![b'a'; 1024 * 1024 + 7];
    let payload_size = payload.len().to_string();
    let manifest_size = MANIFEST.len().to_string();
    let tarball = TarballBuilder::ustar()
        .add_pax_extensions([("size", payload_size.as_bytes())])
        .add_file("foo-0.0.1/src/lib.rs", &payload)
        .add_pax_extensions([("size", manifest_size.as_bytes())])
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .build();

    assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
}

#[tokio::test]
async fn test_matching_pax_size() {
    let manifest_size = MANIFEST.len().to_string();
    let tarball = TarballBuilder::ustar()
        .add_pax_extensions([("size", manifest_size.as_bytes())])
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .build();

    assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
}

#[tokio::test]
async fn test_repeated_pax_size_mismatch() {
    let manifest_size = MANIFEST.len().to_string();
    // The final size matches the tar header, but every size record must match.
    let tarball = TarballBuilder::ustar()
        .add_pax_extensions([
            ("size", "2048".as_bytes()),
            ("size", manifest_size.as_bytes()),
        ])
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_symlink("smuggled", "/etc/issue")
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 0: decode policy rejected input: pax extended header contains duplicate record size");
}

#[tokio::test]
async fn test_repeated_pax_path() {
    // Pax gives the last `path` record precedence, but the `tar` crate
    // that Cargo uses for extraction picks the first one.
    let tarball = TarballBuilder::ustar()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_pax_extensions([
            ("path", "foo-0.0.1/build.rs".as_bytes()),
            ("path", "foo-0.0.1/src/lib.rs".as_bytes()),
        ])
        .add_file("foo-0.0.1/src/lib.rs", b"fn main() {}")
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 1024: decode policy rejected input: pax extended header contains duplicate record path");
}
