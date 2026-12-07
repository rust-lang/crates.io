use crate::utils::{MANIFEST, STRICT};
use claims::{assert_err, assert_ok};
use crates_io_tarball::{TarballBuilder, process_tarball};
use insta::{assert_debug_snapshot, assert_snapshot};

#[tokio::test]
async fn test_basic() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_dir("foo-0.0.1")
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_debug_snapshot!(tarball_info);

    let err = assert_err!(process_tarball("bar-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"invalid path found: foo-0.0.1/Cargo.toml");
}
