use crate::utils::{MANIFEST, STRICT};
use claims::{assert_ok, assert_some};
use crates_io_tarball::{TarballBuilder, process_tarball};
use insta::assert_debug_snapshot;

#[tokio::test]
async fn test_incomplete_vcs_info() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file("foo-0.0.1/.cargo_vcs_info.json", br#"{"unknown": "field"}"#)
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_some!(&tarball_info.vcs_info);
    assert_debug_snapshot!(tarball_info);
}

#[tokio::test]
async fn test_vcs_info() {
    let vcs_info = br#"{"path_in_vcs": "path/in/vcs"}"#;
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file("foo-0.0.1/.cargo_vcs_info.json", vcs_info)
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_some!(&tarball_info.vcs_info);
    assert_debug_snapshot!(tarball_info);
}
