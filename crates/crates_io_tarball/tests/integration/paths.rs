use crate::utils::{MANIFEST, STRICT};
use claims::assert_err;
use crates_io_tarball::{TarballBuilder, process_tarball};
use insta::assert_snapshot;

#[tokio::test]
async fn test_parent_component() {
    let mut builder = TarballBuilder::new().add_file("foo-0.0.1/Cargo.toml", MANIFEST);

    let mut header = tar::Header::new_gnu();
    let path = b"foo-0.0.1/../outside";
    // `tar::Header::set_path()` rejects parent components, so construct the
    // untrusted path from raw bytes.
    header.as_mut_bytes()[..path.len()].copy_from_slice(path);
    header.set_size(0);
    header.set_cksum();
    builder.as_mut().append(&header, b"".as_slice()).unwrap();

    let tarball = builder.build();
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
