use crate::utils::{MANIFEST, STRICT};
use claims::{assert_none, assert_ok};
use crates_io_tarball::{TarballBuilder, process_tarball};
use insta::assert_debug_snapshot;

#[tokio::test]
async fn test_ignores_directories_during_target_discovery() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_dir("foo-0.0.1/build.rs")
        .add_dir("foo-0.0.1/src/lib.rs")
        .add_dir("foo-0.0.1/src/main.rs")
        .add_dir("foo-0.0.1/src/bin/tool.rs")
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);

    assert_none!(tarball_info.manifest.package.unwrap().build);
    assert_none!(tarball_info.manifest.lib);
    assert!(tarball_info.manifest.bin.is_empty());
}

#[tokio::test]
async fn test_lib() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file("foo-0.0.1/src/lib.rs", b"pub fn foo() {}")
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_debug_snapshot!(tarball_info);
}

#[tokio::test]
async fn test_lib_with_bins_and_example() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file("foo-0.0.1/examples/how-to-use-foo.rs", b"fn main() {}")
        .add_file("foo-0.0.1/src/lib.rs", b"pub fn foo() {}")
        .add_file("foo-0.0.1/src/bin/foo.rs", b"fn main() {}")
        .add_file("foo-0.0.1/src/bin/bar.rs", b"fn main() {}")
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_debug_snapshot!(tarball_info);
}

#[tokio::test]
async fn test_app() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .add_file("foo-0.0.1/src/main.rs", b"fn main() {}")
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_debug_snapshot!(tarball_info);
}
