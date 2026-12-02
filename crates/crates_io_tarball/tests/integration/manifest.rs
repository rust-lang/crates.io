use crate::utils::{LEGACY, MANIFEST, STRICT, describe_result};
use claims::{assert_err, assert_ok};
use crates_io_tarball::{TarballBuilder, process_tarball};
use insta::{assert_debug_snapshot, assert_snapshot};

#[tokio::test]
async fn test_manifest() {
    let manifest = br#"
        [package]
        name = "foo"
        version = "0.0.1"
        rust-version = "1.59"
        readme = "README.md"
        repository = "https://github.com/foo/bar"
        "#;
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", manifest)
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_debug_snapshot!(tarball_info);
}

#[tokio::test]
async fn test_manifest_with_project() {
    let manifest = br#"
        [project]
        name = "foo"
        version = "0.0.1"
        rust-version = "1.23"
        "#;
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", manifest)
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_debug_snapshot!(tarball_info);
}

#[tokio::test]
async fn test_manifest_with_default_readme() {
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", MANIFEST)
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_debug_snapshot!(tarball_info);
}

#[tokio::test]
async fn test_manifest_with_boolean_readme() {
    let manifest = br#"
        [package]
        name = "foo"
        version = "0.0.1"
        readme = false
        "#;
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", manifest)
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_debug_snapshot!(tarball_info);
}

#[tokio::test]
async fn test_lowercase_manifest() {
    let manifest = br#"
        [package]
        name = "foo"
        version = "0.0.1"
        repository = "https://github.com/foo/bar"
        "#;
    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/cargo.toml", manifest)
        .build();

    let tarball_info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_debug_snapshot!(tarball_info);
}

#[tokio::test]
async fn test_incorrect_manifest_casing() {
    let process = async |file| {
        let tarball = TarballBuilder::new()
            .add_file(&format!("foo-0.0.1/{file}"), MANIFEST)
            .build();

        process_tarball("foo-0.0.1", &*tarball, STRICT).await
    };

    let err = assert_err!(process("CARGO.TOML").await);
    assert_snapshot!(err, @r#"Cargo.toml manifest is incorrectly cased: "CARGO.TOML""#);

    let err = assert_err!(process("Cargo.Toml").await);
    assert_snapshot!(err, @r#"Cargo.toml manifest is incorrectly cased: "Cargo.Toml""#);
}

#[tokio::test]
async fn test_multiple_manifests() {
    let process = async |files: &[&str], policy| {
        let tarball = files
            .iter()
            .fold(TarballBuilder::new(), |builder, file| {
                let manifest = format!(
                    "[package]\nname = \"foo\"\nversion = \"0.0.1\"\ndescription = \"{file}\"\n"
                );
                builder.add_file(&format!("foo-0.0.1/{file}"), manifest.as_bytes())
            })
            .build();

        match process_tarball("foo-0.0.1", &*tarball, policy).await {
            Ok(info) => {
                let description = info.manifest.package.unwrap().description.unwrap();
                format!("ok: {}", description.as_local().unwrap())
            }
            Err(error) => error.to_string(),
        }
    };

    let files = ["cargo.toml", "Cargo.toml"];
    assert_snapshot!(process(&files, STRICT).await, @r#"more than one Cargo.toml manifest in tarball: ["foo-0.0.1/Cargo.toml", "foo-0.0.1/cargo.toml"]"#);
    assert_snapshot!(process(&files, LEGACY).await, @r#"more than one Cargo.toml manifest in tarball: ["foo-0.0.1/Cargo.toml", "foo-0.0.1/cargo.toml"]"#);

    let files = ["Cargo.toml", "Cargo.Toml"];
    assert_snapshot!(process(&files, STRICT).await, @r#"more than one Cargo.toml manifest in tarball: ["foo-0.0.1/Cargo.Toml", "foo-0.0.1/Cargo.toml"]"#);
    assert_snapshot!(process(&files, LEGACY).await, @r#"more than one Cargo.toml manifest in tarball: ["foo-0.0.1/Cargo.Toml", "foo-0.0.1/Cargo.toml"]"#);

    let files = ["Cargo.toml", "cargo.toml", "CARGO.TOML"];
    assert_snapshot!(process(&files, STRICT).await, @r#"more than one Cargo.toml manifest in tarball: ["foo-0.0.1/CARGO.TOML", "foo-0.0.1/Cargo.toml", "foo-0.0.1/cargo.toml"]"#);
    assert_snapshot!(process(&files, LEGACY).await, @r#"more than one Cargo.toml manifest in tarball: ["foo-0.0.1/CARGO.TOML", "foo-0.0.1/Cargo.toml", "foo-0.0.1/cargo.toml"]"#);

    let files = ["cargo.toml", "Cargo.Toml"];
    assert_snapshot!(process(&files, STRICT).await, @r#"more than one Cargo.toml manifest in tarball: ["foo-0.0.1/Cargo.Toml", "foo-0.0.1/cargo.toml"]"#);
    assert_snapshot!(process(&files, LEGACY).await, @r#"more than one Cargo.toml manifest in tarball: ["foo-0.0.1/Cargo.Toml", "foo-0.0.1/cargo.toml"]"#);

    let files = ["CARGO.TOML", "Cargo.Toml"];
    assert_snapshot!(process(&files, STRICT).await, @r#"more than one Cargo.toml manifest in tarball: ["foo-0.0.1/CARGO.TOML", "foo-0.0.1/Cargo.Toml"]"#);
    assert_snapshot!(process(&files, LEGACY).await, @r#"more than one Cargo.toml manifest in tarball: ["foo-0.0.1/CARGO.TOML", "foo-0.0.1/Cargo.Toml"]"#);
}

#[tokio::test]
async fn test_inherited_dependencies() {
    let process = async |table| {
        let manifest = format!(
            "[package]\nname = \"foo\"\nversion = \"0.0.1\"\n\n[{table}]\nserde.workspace = true\n"
        );
        let tarball = TarballBuilder::new()
            .add_file("foo-0.0.1/Cargo.toml", manifest.as_bytes())
            .build();

        describe_result(process_tarball("foo-0.0.1", &*tarball, STRICT).await)
    };

    assert_snapshot!(process("dependencies").await, @"Cargo.toml manifest is invalid: value from workspace hasn't been set");
    assert_snapshot!(process("dev-dependencies").await, @"Cargo.toml manifest is invalid: value from workspace hasn't been set");
    assert_snapshot!(process("build-dependencies").await, @"Cargo.toml manifest is invalid: value from workspace hasn't been set");
    assert_snapshot!(process("target.'cfg(unix)'.dependencies").await, @"Cargo.toml manifest is invalid: value from workspace hasn't been set");
    assert_snapshot!(process("target.'cfg(unix)'.dev-dependencies").await, @"Cargo.toml manifest is invalid: value from workspace hasn't been set");
    assert_snapshot!(process("target.'cfg(unix)'.build-dependencies").await, @"Cargo.toml manifest is invalid: value from workspace hasn't been set");
}

#[tokio::test]
async fn test_duplicate_manifest() {
    let manifest = |description: &str| {
        format!("[package]\nname = \"foo\"\nversion = \"0.0.1\"\ndescription = \"{description}\"\n")
    };

    let tarball = TarballBuilder::new()
        .add_file("foo-0.0.1/Cargo.toml", manifest("first").as_bytes())
        .add_file("foo-0.0.1/Cargo.toml", manifest("second").as_bytes())
        .build();

    let err = assert_err!(process_tarball("foo-0.0.1", &*tarball, STRICT).await);
    assert_snapshot!(err, @"duplicate path found: foo-0.0.1/Cargo.toml");

    let info = assert_ok!(process_tarball("foo-0.0.1", &*tarball, LEGACY).await);
    let description = info.manifest.package.unwrap().description.unwrap();
    assert_snapshot!(description.as_local().unwrap(), @"second");
}
