use crate::utils::{LEGACY, MANIFEST, STRICT, describe_result};
use claims::{assert_err, assert_ok};
use crates_io_tarball::{TarballBuilder, TarballPolicy, process_tarball};
use insta::assert_snapshot;

fn tarball_with_entry_type(entry_type: tar::EntryType) -> Vec<u8> {
    let mut builder = TarballBuilder::new().add_file("foo-0.0.1/Cargo.toml", MANIFEST);

    let mut header = tar::Header::new_gnu();
    header.set_path("foo-0.0.1/bar").unwrap();
    header.set_size(0);
    header.set_entry_type(entry_type);
    if entry_type.is_hard_link() || entry_type.is_symlink() {
        header.set_link_name("foo-0.0.1/target").unwrap();
    }
    if entry_type.is_gnu_sparse() {
        header.as_gnu_mut().unwrap().set_real_size(0);
    }
    header.set_cksum();
    builder.as_mut().append(&header, &[][..]).unwrap();

    builder.build()
}

#[tokio::test]
async fn test_unexpected_entry_types() {
    let unexpected_entry_types = [
        tar::EntryType::new(b'Z'),
        tar::EntryType::contiguous(),
        tar::EntryType::new(b'S'),
        tar::EntryType::hard_link(),
        tar::EntryType::symlink(),
        tar::EntryType::character_special(),
        tar::EntryType::block_special(),
        tar::EntryType::fifo(),
    ];

    let mut results = String::new();
    for entry_type in unexpected_entry_types {
        let tarball = tarball_with_entry_type(entry_type);
        let result = process_tarball("foo-0.0.1", &*tarball, STRICT).await;
        let typeflag = entry_type.as_byte() as char;
        results.push_str(&format!("'{typeflag}': {}\n", describe_result(result)));
    }
    assert_snapshot!(results, @"
    'Z': uploaded tarball is invalid: at byte 1024: unsupported tar typeflag 90
    '7': uploaded tarball is invalid: at byte 1024: decode policy rejected input: contiguous files (typeflag '7') are not allowed
    'S': uploaded tarball is invalid: at byte 1024: unsupported tar typeflag 83
    '1': unexpected tar entry type Link found: foo-0.0.1/bar
    '2': unexpected tar entry type Symlink found: foo-0.0.1/bar
    '3': unexpected tar entry type Char found: foo-0.0.1/bar
    '4': unexpected tar entry type Block found: foo-0.0.1/bar
    '6': unexpected tar entry type Fifo found: foo-0.0.1/bar
    ");
}

#[tokio::test]
async fn test_contiguous_file_in_legacy_mode() {
    let tarball = tarball_with_entry_type(tar::EntryType::contiguous());
    assert_ok!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
}

#[tokio::test]
async fn test_directory_with_payload() {
    // The directory payload holds the header of a binary target, which
    // readers that honor the directory size skip over.
    let mut hidden = tar::Header::new_gnu();
    hidden.set_path("foo-0.0.1/src/main.rs").unwrap();
    hidden.set_size(0);
    hidden.set_cksum();

    let mut header = tar::Header::new_gnu();
    header.set_path("foo-0.0.1/src/").unwrap();
    header.set_entry_type(tar::EntryType::Directory);
    header.set_size(512);
    header.set_cksum();

    let mut builder = TarballBuilder::new().add_file("foo-0.0.1/Cargo.toml", MANIFEST);
    builder
        .as_mut()
        .append(&header, &hidden.as_bytes()[..])
        .unwrap();
    let tarball = builder.build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 1024: member type Directory cannot carry payload size 512");

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 1024: member type Directory cannot carry payload size 512");
}

#[tokio::test]
async fn test_size_limit() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .build();

    let policy = TarballPolicy {
        unpack_size: tarball.len() as u64 - 1,
        ..STRICT
    };
    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, policy).await);
    assert_snapshot!(err, @"uploaded tarball is malformed or too large when decompressed");
}

#[tokio::test]
async fn test_entry_limit() {
    let tarball = TarballBuilder::ustar()
        .add_pax_extensions([("comment", b"metadata".as_slice())])
        .add_dir("foo-0.0.1")
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_dir("foo-0.0.1/src")
        .add_file("foo-0.0.1/src/lib.rs", b"pub fn foo() {}")
        .build();

    let policy = TarballPolicy {
        entries: Some(4),
        ..STRICT
    };
    assert_ok!(process_tarball("foo-0.0.1", &*tarball, policy).await);

    let policy = TarballPolicy {
        entries: Some(3),
        ..STRICT
    };
    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, policy).await);
    assert_snapshot!(err, @"uploaded tarball contains more than 3 entries");
}

#[tokio::test]
async fn test_metadata_size_limit() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .build();

    let policy = TarballPolicy {
        metadata_file_size: MANIFEST.len() as u64,
        ..STRICT
    };
    assert_ok!(process_tarball("foo-0.0.1", &*tarball, policy).await);

    let policy = TarballPolicy {
        metadata_file_size: MANIFEST.len() as u64 - 1,
        ..STRICT
    };
    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, policy).await);
    assert_snapshot!(err, @"metadata file `foo-0.0.1/Cargo.toml` exceeds the maximum size of 40 bytes");

    let vcs_info = br#"{"path_in_vcs": "a/path/that/is/longer/than/the/manifest"}"#;
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file("foo-0.0.1/.cargo_vcs_info.json", vcs_info)
        .build();

    let policy = TarballPolicy {
        metadata_file_size: MANIFEST.len() as u64,
        ..STRICT
    };
    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, policy).await);
    assert_snapshot!(err, @"metadata file `foo-0.0.1/.cargo_vcs_info.json` exceeds the maximum size of 41 bytes");

    // Entries other than the two metadata files are not affected by the limit.
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file("foo-0.0.1/src/lib.rs", &[b'a'; 4096])
        .build();

    let policy = TarballPolicy {
        metadata_file_size: MANIFEST.len() as u64,
        ..STRICT
    };
    assert_ok!(process_tarball("foo-0.0.1", &*tarball, policy).await);
}

#[tokio::test]
async fn test_duplicate_files() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file("foo-0.0.1/src/lib.rs", b"")
        .add_file("foo-0.0.1/src/lib.rs", b"")
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"duplicate path found: foo-0.0.1/src/lib.rs");

    assert_ok!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
}

#[tokio::test]
async fn test_duplicate_directories() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_dir("foo-0.0.1/src")
        .add_dir_with_raw_path("foo-0.0.1/src/")
        .add_file("foo-0.0.1/src/lib.rs", b"")
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"duplicate path found: foo-0.0.1/src/");

    assert_ok!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
}

/// Builds a tarball with a manifest and the given entries. Paths ending in
/// `/` become directory entries.
fn tarball_with_paths(paths: &[&str]) -> Vec<u8> {
    let builder = TarballBuilder::new().add_file("foo-0.0.1/Cargo.toml", MANIFEST);
    let builder = paths.iter().fold(builder, |builder, path| {
        let path = format!("foo-0.0.1/{path}");
        if path.ends_with('/') {
            builder.add_dir_with_raw_path(&path)
        } else {
            builder.add_file(&path, b"")
        }
    });
    builder.build()
}

#[tokio::test]
async fn test_file_directory_conflicts() {
    let cases: &[&[&str]] = &[
        &["src/lib.rs", "src/lib.rs/bar"],
        &["src/lib.rs/bar", "src/lib.rs"],
        &["src/lib.rs", "src/lib.rs/"],
        &["src/lib.rs/", "src/lib.rs"],
        &["src/foo", "src/foo.rs", "src/foo/bar"],
        &["src/foo", "src/foo-bar", "src/foo.rs"],
        &["src/", "src/lib.rs"],
    ];

    let mut results = String::new();
    for paths in cases {
        let tarball = tarball_with_paths(paths);
        let result = process_tarball("foo-0.0.1", &*tarball, STRICT).await;
        results.push_str(&format!("{paths:?}: {}\n", describe_result(result)));
    }
    assert_snapshot!(results, @r#"
    ["src/lib.rs", "src/lib.rs/bar"]: path is used as both file and directory: foo-0.0.1/src/lib.rs
    ["src/lib.rs/bar", "src/lib.rs"]: path is used as both file and directory: foo-0.0.1/src/lib.rs
    ["src/lib.rs", "src/lib.rs/"]: path is used as both file and directory: foo-0.0.1/src/lib.rs
    ["src/lib.rs/", "src/lib.rs"]: path is used as both file and directory: foo-0.0.1/src/lib.rs
    ["src/foo", "src/foo.rs", "src/foo/bar"]: path is used as both file and directory: foo-0.0.1/src/foo
    ["src/foo", "src/foo-bar", "src/foo.rs"]: ok
    ["src/", "src/lib.rs"]: ok
    "#);

    let tarball = tarball_with_paths(&["src/lib.rs", "src/lib.rs/bar"]);
    assert_ok!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
}
