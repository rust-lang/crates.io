use crate::utils::{LEGACY, MANIFEST, STRICT, describe_result};
use claims::assert_err;
use crates_io_tarball::{TarballBuilder, process_tarball};
use insta::assert_snapshot;

#[tokio::test]
async fn test_parent_component() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file_with_raw_path("foo-0.0.1/../outside", b"")
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"invalid path found: foo-0.0.1/../outside");
}

#[cfg(unix)]
#[tokio::test]
async fn test_non_utf8_path() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let mut builder = TarballBuilder::new().add_file("foo-0.0.1/Cargo.toml", MANIFEST);

    let mut header = tar::Header::new_gnu();
    header
        .set_path(OsStr::from_bytes(b"foo-0.0.1/\xff"))
        .unwrap();
    header.set_size(0);
    header.set_cksum();
    builder.as_mut().append(&header, b"".as_slice()).unwrap();

    let tarball = builder.build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 1024: path is not valid UTF-8");
}

#[tokio::test]
async fn test_non_canonical_paths() {
    let process = async |path: &str, policy| {
        let tarball = TarballBuilder::new()
            .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
            .add_file_with_raw_path(path, b"")
            .build();

        describe_result(process_tarball("foo-0.0.1", &*tarball, policy).await)
    };

    let path = "foo-0.0.1/./src/lib.rs";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1/./src/lib.rs");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1/./src/lib.rs");

    let path = "foo-0.0.1/src/.";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1/src/.");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1/src/.");

    let path = "foo-0.0.1//src/lib.rs";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1//src/lib.rs");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1//src/lib.rs");

    let path = "foo-0.0.1/src//lib.rs";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1/src//lib.rs");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1/src//lib.rs");

    let path = "foo-0.0.1/src/lib.rs/";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1/src/lib.rs/");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1/src/lib.rs/");

    let path = "foo-0.0.1/";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1/");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1/");

    let path = "foo-0.0.1";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1");

    let path = "./foo-0.0.1/src/lib.rs";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: ./foo-0.0.1/src/lib.rs");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: ./foo-0.0.1/src/lib.rs");

    let path = "/foo-0.0.1/src/lib.rs";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: /foo-0.0.1/src/lib.rs");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: /foo-0.0.1/src/lib.rs");
}

#[tokio::test]
async fn test_non_canonical_dir_paths() {
    let process = async |path: &str, policy| {
        let tarball = TarballBuilder::new()
            .add_dir_with_raw_path(path)
            .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
            .build();

        describe_result(process_tarball("foo-0.0.1", &*tarball, policy).await)
    };

    for path in ["foo-0.0.1/", "foo-0.0.1", "foo-0.0.1/src/", "foo-0.0.1/src"] {
        assert_eq!(process(path, STRICT).await, "ok", "{path}");
        assert_eq!(process(path, LEGACY).await, "ok", "{path}");
    }

    let path = "foo-0.0.1/./src/";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1/./src/");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1/./src/");

    let path = "foo-0.0.1/src/.";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1/src/.");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1/src/.");

    let path = "foo-0.0.1//src/";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1//src/");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1//src/");

    let path = "foo-0.0.1/src//";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1/src//");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1/src//");

    let path = "foo-0.0.1/../src/";
    assert_snapshot!(process(path, STRICT).await, @"invalid path found: foo-0.0.1/../src/");
    assert_snapshot!(process(path, LEGACY).await, @"invalid path found: foo-0.0.1/../src/");
}

#[tokio::test]
async fn test_nul_in_path() {
    let tarball = TarballBuilder::ustar()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_pax_extensions([("path", b"foo-0.0.1/src/li\0b.rs".as_slice())])
        .add_file("foo-0.0.1/src/lib.rs", b"")
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 2048: effective member path contains a NUL byte");
}

#[tokio::test]
async fn test_unsupported_path_characters() {
    let process_file = async |path: &str, policy| {
        let tarball = TarballBuilder::new()
            .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
            .add_file_with_raw_path(path, b"")
            .build();

        describe_result(process_tarball("foo-0.0.1", &*tarball, policy).await)
    };

    let process_dir = async |path: &str, policy| {
        let tarball = TarballBuilder::new()
            .add_dir_with_raw_path(path)
            .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
            .build();

        describe_result(process_tarball("foo-0.0.1", &*tarball, policy).await)
    };

    let path = r"foo-0.0.1/src\lib.rs";
    assert_snapshot!(process_file(path, STRICT).await, @r#"path contains unsupported character '\\': "foo-0.0.1/src\\lib.rs""#);
    assert_snapshot!(process_file(path, LEGACY).await, @"ok");

    let path = "foo-0.0.1/C:/lib.rs";
    assert_snapshot!(process_file(path, STRICT).await, @r#"path contains unsupported character ':': "foo-0.0.1/C:/lib.rs""#);
    assert_snapshot!(process_file(path, LEGACY).await, @"ok");

    let path = "foo-0.0.1/\u{feff}lib.rs";
    assert_snapshot!(process_file(path, STRICT).await, @r#"path contains unsupported character '\u{feff}': "foo-0.0.1/\u{feff}lib.rs""#);
    assert_snapshot!(process_file(path, LEGACY).await, @"ok");

    let path = "foo-0.0.1/a:b/";
    assert_snapshot!(process_dir(path, STRICT).await, @r#"path contains unsupported character ':': "foo-0.0.1/a:b/""#);
    assert_snapshot!(process_dir(path, LEGACY).await, @"ok");

    for character in "<>\"|?*".chars() {
        let path = format!("foo-0.0.1/a{character}b/lib.rs");
        let error = format!("path contains unsupported character {character:?}: {path:?}");
        assert_eq!(process_file(&path, STRICT).await, error);
        assert_eq!(process_file(&path, LEGACY).await, "ok");
    }

    for character in "\u{1}\n\u{1b}\u{1f}\u{7f}\u{80}\u{9f}".chars() {
        let path = format!("foo-0.0.1/a{character}b.rs");
        let error = format!("path contains unsupported character {character:?}: {path:?}");
        assert_eq!(process_file(&path, STRICT).await, error);
        assert_eq!(process_file(&path, LEGACY).await, "ok");
    }

    // Soft hyphen, zero-width joiner, line separator, right-to-left override,
    // word joiner, Hangul filler and a tag character
    for character in "\u{ad}\u{200d}\u{2028}\u{202e}\u{2060}\u{3164}\u{e0061}".chars() {
        let path = format!("foo-0.0.1/a{character}b.rs");
        let error = format!("path contains unsupported character {character:?}: {path:?}");
        assert_eq!(process_file(&path, STRICT).await, error);
        assert_eq!(process_file(&path, LEGACY).await, "ok");
    }

    // Emoji names use variation selectors, and macOS puts a narrow no-break
    // space in screenshot names.
    for name in ["\u{2764}\u{fe0f}.png", "Screenshot 9.41\u{202f}AM.png"] {
        let path = format!("foo-0.0.1/{name}");
        assert_eq!(process_file(&path, STRICT).await, "ok");
        assert_eq!(process_file(&path, LEGACY).await, "ok");
    }
}

#[tokio::test]
async fn test_trailing_dot_or_space() {
    let process_file = async |path: &str, policy| {
        let tarball = TarballBuilder::new()
            .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
            .add_file_with_raw_path(path, b"")
            .build();

        describe_result(process_tarball("foo-0.0.1", &*tarball, policy).await)
    };

    let process_dir = async |path: &str, policy| {
        let tarball = TarballBuilder::new()
            .add_dir_with_raw_path(path)
            .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
            .build();

        describe_result(process_tarball("foo-0.0.1", &*tarball, policy).await)
    };

    let path = "foo-0.0.1/src/lib.rs.";
    assert_snapshot!(process_file(path, STRICT).await, @r#"path component ends with a dot or space: "foo-0.0.1/src/lib.rs.""#);
    assert_snapshot!(process_file(path, LEGACY).await, @"ok");

    let path = "foo-0.0.1/src/lib.rs ";
    assert_snapshot!(process_file(path, STRICT).await, @r#"path component ends with a dot or space: "foo-0.0.1/src/lib.rs ""#);
    assert_snapshot!(process_file(path, LEGACY).await, @"ok");

    let path = "foo-0.0.1/src./lib.rs";
    assert_snapshot!(process_file(path, STRICT).await, @r#"path component ends with a dot or space: "foo-0.0.1/src./lib.rs""#);
    assert_snapshot!(process_file(path, LEGACY).await, @"ok");

    let path = "foo-0.0.1/src /lib.rs";
    assert_snapshot!(process_file(path, STRICT).await, @r#"path component ends with a dot or space: "foo-0.0.1/src /lib.rs""#);
    assert_snapshot!(process_file(path, LEGACY).await, @"ok");

    let path = "foo-0.0.1/.../lib.rs";
    assert_snapshot!(process_file(path, STRICT).await, @r#"path component ends with a dot or space: "foo-0.0.1/.../lib.rs""#);
    assert_snapshot!(process_file(path, LEGACY).await, @"ok");

    let path = "foo-0.0.1/src.";
    assert_snapshot!(process_dir(path, STRICT).await, @r#"path component ends with a dot or space: "foo-0.0.1/src.""#);
    assert_snapshot!(process_dir(path, LEGACY).await, @"ok");

    let path = "foo-0.0.1/src./";
    assert_snapshot!(process_dir(path, STRICT).await, @r#"path component ends with a dot or space: "foo-0.0.1/src./""#);
    assert_snapshot!(process_dir(path, LEGACY).await, @"ok");

    let path = "foo-0.0.1/src /";
    assert_snapshot!(process_dir(path, STRICT).await, @r#"path component ends with a dot or space: "foo-0.0.1/src /""#);
    assert_snapshot!(process_dir(path, LEGACY).await, @"ok");

    for name in [".gitignore", "a.b", "a b", " a", "..a", "a\u{a0}"] {
        let file = format!("foo-0.0.1/{name}");
        assert_eq!(process_file(&file, STRICT).await, "ok", "{file:?}");
        assert_eq!(process_file(&file, LEGACY).await, "ok", "{file:?}");

        let dir = format!("foo-0.0.1/{name}/");
        assert_eq!(process_dir(&dir, STRICT).await, "ok", "{dir:?}");
        assert_eq!(process_dir(&dir, LEGACY).await, "ok", "{dir:?}");
    }
}

#[tokio::test]
async fn test_path_length_limits() {
    let with_manifest = || TarballBuilder::new().add_file("foo-0.0.1/Cargo.toml", MANIFEST);
    let file = |path: &str| with_manifest().add_file(path, b"").build();
    let dir = |path: &str| with_manifest().add_dir(path).build();

    let process = async |tarball: Vec<u8>| {
        let strict = describe_result(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
        let legacy = describe_result(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
        assert_eq!(strict, legacy);
        strict
    };

    let max_name = format!("foo-0.0.1/{}", "a".repeat(255));
    assert_eq!(process(file(&max_name)).await, "ok");
    assert_eq!(process(dir(&max_name)).await, "ok");

    let long_name = format!("foo-0.0.1/{}", "a".repeat(256));
    let error = format!("path component exceeds the maximum length of 255 bytes: {long_name}");
    assert_eq!(process(file(&long_name)).await, error);
    assert_eq!(process(dir(&long_name)).await, error);

    let max_path = format!("foo-0.0.1/{}/{}/c", "a".repeat(255), "b".repeat(243));
    assert_eq!(max_path.len(), 511);
    assert_eq!(process(file(&max_path)).await, "ok");
    assert_eq!(process(dir(&max_path)).await, "ok");

    let long_path = format!("foo-0.0.1/{}/{}/c", "a".repeat(255), "b".repeat(244));
    assert_eq!(long_path.len(), 512);
    let error = format!("path exceeds the maximum length of 511 bytes: {long_path}");
    assert_eq!(process(file(&long_path)).await, error);
    assert_eq!(process(dir(&long_path)).await, error);
}
