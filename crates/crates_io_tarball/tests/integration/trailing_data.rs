use crate::utils::{LEGACY, MANIFEST, STRICT};
use claims::{assert_err, assert_ok};
use crates_io_tarball::{TarballBuilder, process_tarball};
use insta::assert_snapshot;
use std::io::Read;

#[tokio::test]
async fn test_data_after_end_of_archive() {
    let mut archive = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .build_unzipped();
    archive.extend([0xff; 512]);

    let mut tarball = vec![];
    flate2::read::GzEncoder::new(&*archive, flate2::Compression::default())
        .read_to_end(&mut tarball)
        .unwrap();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 2048: unexpected data after the end-of-archive marker");

    assert_ok!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
}

#[tokio::test]
async fn test_multiple_gzip_members() {
    // A tar archive ends with two 512-byte blocks of zeros.
    const END_OF_ARCHIVE_LEN: usize = 2 * 512;

    // Without its end-of-archive blocks, the tar stream continues in the
    // second gzip member, which only multi-member gzip decoders like
    // `gzip` and `bsdtar` read.
    let mut first = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file("foo-0.0.1/src/lib.rs", b"")
        .build_unzipped();
    first.truncate(first.len() - END_OF_ARCHIVE_LEN);

    let mut tarball = vec![];
    flate2::read::GzEncoder::new(&*first, flate2::Compression::default())
        .read_to_end(&mut tarball)
        .unwrap();

    let second = TarballBuilder::new()
        .add_file("foo-0.0.1/build.rs", b"fn main() {}")
        .build();
    tarball.extend(second);

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 1536: missing two-block end-of-archive marker");

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
    assert_snapshot!(err, @"uploaded tarball is invalid: at byte 1536: missing two-block end-of-archive marker");
}

#[tokio::test]
async fn test_trailing_data() {
    let mut tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .build();
    tarball.push(0);

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"uploaded tarball contains data after the end of the gzip stream");

    assert_ok!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
}
