use crates_io_cargo_toml::{
    Manifest,
    notable_files::{Error, NotableFiles, NotableFilesAnalysis, SourceFile},
};
use insta::assert_snapshot;
use serde_json::{Value, json};
use std::str::FromStr;
use std::time::{Duration, Instant};

fn extract(manifest: &str, files: &[&str]) -> Result<NotableFiles, Error> {
    let mut manifest = Manifest::from_str(manifest).unwrap();
    NotableFiles::extract(&mut manifest, files.iter().copied())
}

fn extract_error(manifest: &str) -> String {
    extract(manifest, &["Cargo.toml"]).unwrap_err().to_string()
}

fn to_json(value: impl serde::Serialize) -> Value {
    serde_json::to_value(value).unwrap()
}

fn from_json<T: serde::de::DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).unwrap()
}

#[test]
fn serializes_compact_notable_files() {
    let expected = json!({ "build": { "path": "build.rs" } });
    let metadata: NotableFiles = from_json(expected.clone());

    assert!(metadata.build.as_ref().unwrap().exists);
    assert_eq!(to_json(metadata), expected);
    let empty: NotableFiles = from_json(json!({}));
    assert_eq!(empty, NotableFiles::default());

    let missing = json!({
        "path": "custom/build.rs",
        "exists": false,
    });
    let missing: SourceFile = from_json(missing);
    assert!(!missing.exists);
}

#[test]
fn serializes_notable_files_analysis() {
    let error_json = json!({ "status": "error" });
    let error: NotableFilesAnalysis = from_json(error_json.clone());
    assert_eq!(to_json(error), error_json);

    let build_only_json = json!({ "build": { "path": "build.rs" } });
    let build_only: NotableFilesAnalysis = from_json(build_only_json.clone());
    assert_eq!(to_json(build_only), build_only_json);

    let empty_success = NotableFilesAnalysis::Success(NotableFiles::default());
    assert_eq!(to_json(&empty_success), json!({}));
    for json in [json!({ "status": "unknown" }), json!({ "unknown": true })] {
        assert_eq!(from_json::<NotableFilesAnalysis>(json), empty_success);
    }
}

#[test]
fn analysis_returns_lib_and_bin_names() {
    let error: NotableFilesAnalysis = from_json(json!({ "status": "error" }));
    assert_eq!(error.has_lib(), None);
    assert_eq!(error.bin_names(), None);

    let empty: NotableFilesAnalysis = from_json(json!({}));
    assert_eq!(empty.has_lib(), Some(false));
    assert_eq!(empty.bin_names(), Some(vec![]));

    let targets: NotableFilesAnalysis = from_json(json!({
        "lib": { "path": "src/lib.rs", "name": "foo" },
        "bins": [
            { "path": "src/main.rs", "name": "foo" },
            { "path": "src/bin/bar.rs", "name": "bar" },
        ],
    }));
    assert_eq!(targets.has_lib(), Some(true));
    assert_eq!(targets.bin_names(), Some(vec!["foo".into(), "bar".into()]));
}

#[test]
fn extracts_custom_and_inferred_targets() {
    let manifest = r#"
        [package]
        name = "target-demo"
        version = "1.0.0"
        edition = "2021"
        build = "./tools/../tools/build.rs"

        [lib]
        name = "custom_library"
        path = "./source/lib.rs"
        crate-type = ["proc-macro"]

        [[bin]]
        name = "custom-binary"
        path = "commands/custom.rs"
        "#;
    let files = [
        "Cargo.toml",
        "tools/build.rs",
        "source/lib.rs",
        "commands/custom.rs",
        "src/main.rs",
        "src/bin/helper.rs",
    ];

    let metadata = extract(manifest, &files).unwrap();
    let json = to_json(metadata);
    let expected = json!({
        "build": { "path": "tools/build.rs" },
        "lib": {
            "path": "source/lib.rs",
            "name": "custom_library",
            "is_proc_macro": true,
        },
        "bins": [
            { "path": "commands/custom.rs", "name": "custom-binary" },
            { "path": "src/bin/helper.rs", "name": "helper" },
            { "path": "src/main.rs", "name": "target-demo" },
        ],
    });

    assert_eq!(json, expected);
}

#[test]
fn explicit_binary_disables_automatic_discovery_for_edition_2015() {
    let manifest = r#"
        [package]
        name = "target-demo"
        version = "1.0.0"

        [[bin]]
        name = "custom-binary"
        path = "commands/custom.rs"
        "#;
    let files = [
        "Cargo.toml",
        "commands/custom.rs",
        "src/main.rs",
        "src/bin/helper.rs",
    ];

    let metadata = extract(manifest, &files).unwrap();
    let json = to_json(metadata);
    let expected = json!({
        "bins": [{
            "path": "commands/custom.rs",
            "name": "custom-binary",
        }],
    });

    assert_eq!(json, expected);
}

#[test]
fn infers_default_targets() {
    let manifest = r#"
        [package]
        name = "target-demo"
        version = "1.0.0"

        [lib]
        proc-macro = true
        "#;
    let files = ["Cargo.toml", "build.rs", "src/lib.rs", "src/main.rs"];

    let metadata = extract(manifest, &files).unwrap();
    let json = to_json(metadata);
    let expected = json!({
        "build": { "path": "build.rs" },
        "lib": {
            "path": "src/lib.rs",
            "name": "target_demo",
            "is_proc_macro": true,
        },
        "bins": [{
            "path": "src/main.rs",
            "name": "target-demo",
        }],
    });

    assert_eq!(json, expected);
}

#[test]
fn preserves_missing_declared_targets() {
    let manifest = r#"
        [package]
        name = "target-demo"
        version = "1.0.0"
        build = "tools/build.rs"

        [lib]
        path = "source/lib.rs"

        [[bin]]
        name = "tool"
        path = "tools/tool.rs"
        "#;

    let metadata = extract(manifest, &["Cargo.toml"]).unwrap();
    let json = to_json(metadata);
    let expected = json!({
        "build": { "path": "tools/build.rs", "exists": false },
        "lib": {
            "path": "source/lib.rs",
            "exists": false,
            "name": "target_demo",
        },
        "bins": [{
            "path": "tools/tool.rs",
            "exists": false,
            "name": "tool",
        }],
    });

    assert_eq!(json, expected);
}

#[test]
fn respects_disabled_build_scripts() {
    let manifest = r#"
        [package]
        name = "target-demo"
        version = "1.0.0"
        build = false
        "#;

    let metadata = extract(manifest, &["Cargo.toml", "build.rs"]).unwrap();
    let json = to_json(metadata);
    let expected = json!({});

    assert_eq!(json, expected);
}

#[test]
fn preserves_missing_default_build_script() {
    let manifest = r#"
        [package]
        name = "target-demo"
        version = "1.0.0"
        build = true
        "#;

    let metadata = extract(manifest, &["Cargo.toml"]).unwrap();
    let build_script = metadata.build.unwrap();
    let expected = SourceFile {
        path: "build.rs".into(),
        exists: false,
    };

    assert_eq!(build_script, expected);
}

#[test]
fn rejects_paths_outside_the_package() {
    let errors = ["../tool.rs", "/tool.rs"].map(|path| {
        let manifest = format!(
            r#"
            [package]
            name = "target-demo"
            version = "1.0.0"

            [[bin]]
            name = "tool"
            path = "{path}"
            "#,
        );
        extract_error(&manifest)
    });

    insta::assert_snapshot!(errors.join("\n"), @r###"
    target path `../tool.rs` is outside the package root
    target path `/tool.rs` is outside the package root
    "###);
}

#[test]
fn rejects_empty_target_paths() {
    let errors = ["", ".", "tools/.."].map(|path| {
        let manifest = format!(
            r#"
            [package]
            name = "target-demo"
            version = "1.0.0"
            build = "{path}"
            "#
        );
        extract_error(&manifest)
    });

    insta::assert_snapshot!(errors.join("\n"), @r###"
    target path `` resolves to the package root
    target path `.` resolves to the package root
    target path `tools/..` resolves to the package root
    "###);
}

#[test]
fn normalizes_inventory_paths_for_directory_style_binaries() {
    let manifest = r#"
        [package]
        name = "target-demo"
        version = "1.0.0"
        "#;
    let files = ["Cargo.toml", "./src/bin/other/../helper/main.rs"];

    let metadata = extract(manifest, &files).unwrap();
    let json = to_json(metadata);
    let expected = json!({
        "bins": [{
            "path": "src/bin/helper/main.rs",
            "name": "helper",
        }],
    });

    assert_eq!(json, expected);
}

#[test]
fn discovers_targets_in_unsorted_inventory() {
    let manifest = r#"
        [package]
        name = "target-demo"
        version = "1.0.0"
        edition = "2021"

        [[bin]]
        name = "custom-binary"
        path = "commands/custom.rs"
        "#;

    let files = [
        "src/binary/main.rs",
        "src/bin/tool/main.rs",
        "Cargo.toml",
        "src/bin-old/main.rs",
        "src/bin/helper.rs",
        "src/bin.rs",
        "src/bin/tool/extra.rs",
        "commands/custom.rs",
    ];

    let metadata = extract(manifest, &files).unwrap();
    let json = to_json(metadata);
    let expected = json!({
        "bins": [
            { "path": "commands/custom.rs", "name": "custom-binary" },
            { "path": "src/bin/helper.rs", "name": "helper" },
            { "path": "src/bin/tool/main.rs", "name": "tool" },
        ],
    });

    assert_eq!(json, expected);
}

#[test]
fn discovers_many_binaries_quickly() {
    let manifest = r#"
        [package]
        name = "target-demo"
        version = "1.0.0"
        edition = "2021"
        "#;

    let bins = (0..30_000)
        .map(|i| format!("src/bin/b{i}.rs"))
        .collect::<Vec<_>>();
    let mut files = vec!["Cargo.toml", "src/lib.rs"];
    files.extend(bins.iter().map(String::as_str));

    let start = Instant::now();
    let metadata = extract(manifest, &files).unwrap();
    let elapsed = start.elapsed();

    assert_eq!(metadata.bins.len(), 30_000);
    assert!(
        elapsed < Duration::from_secs(10),
        "target discovery took {elapsed:?}"
    );
}

#[test]
fn rejects_unresolved_targets() {
    let manifest = r#"
        [package]
        name = "target-demo"
        version = "1.0.0"

        [[bin]]
        name = "tool"
        "#;

    let error = extract_error(manifest);

    insta::assert_snapshot!(error, @"binary `tool` target is missing its `path` field");
}

fn readme_manifest(readme: &str) -> String {
    format!(
        r#"
        [package]
        name = "target-demo"
        version = "1.0.0"
        {readme}
        "#
    )
}

fn extract_readme(readme: &str, files: &[&str]) -> Value {
    let metadata = extract(&readme_manifest(readme), files).unwrap();
    to_json(metadata.readme)
}

#[test]
fn extracts_declared_readme() {
    let files = ["Cargo.toml", "docs/README.md"];
    let readme = extract_readme(r#"readme = "./docs/README.md""#, &files);
    assert_eq!(readme, json!({ "path": "docs/README.md" }));

    let readme = extract_readme(r#"readme = "docs/missing.md""#, &files);
    let expected = json!({ "path": "docs/missing.md", "exists": false });
    assert_eq!(readme, expected);
}

#[test]
fn preserves_readme_outside_the_package() {
    let files = ["Cargo.toml", "README.md"];

    let readme = extract_readme(r#"readme = "../README.md""#, &files);
    let expected = json!({ "path": "../README.md", "exists": false });
    assert_eq!(readme, expected);

    let readme = extract_readme(r#"readme = "/README.md""#, &files);
    let expected = json!({ "path": "/README.md", "exists": false });
    assert_eq!(readme, expected);

    let readme = extract_readme(r#"readme = ".""#, &files);
    let expected = json!({ "path": ".", "exists": false });
    assert_eq!(readme, expected);
}

#[test]
fn uses_readme_md_for_enabled_readme() {
    let readme = extract_readme("readme = true", &["Cargo.toml", "README.md", "README"]);
    assert_eq!(readme, json!({ "path": "README.md" }));

    let readme = extract_readme("readme = true", &["Cargo.toml", "README"]);
    assert_eq!(readme, json!({ "path": "README.md", "exists": false }));
}

#[test]
fn respects_disabled_readme() {
    let readme = extract_readme("readme = false", &["Cargo.toml", "README.md"]);
    assert_eq!(readme, Value::Null);
}

#[test]
fn detects_default_readme() {
    let files = ["Cargo.toml", "README", "README.md", "README.txt"];
    assert_eq!(extract_readme("", &files), json!({ "path": "README.md" }));

    let files = ["Cargo.toml", "README.txt", "README"];
    assert_eq!(extract_readme("", &files), json!({ "path": "README.txt" }));

    let files = ["Cargo.toml", "README"];
    assert_eq!(extract_readme("", &files), json!({ "path": "README" }));

    let files = ["Cargo.toml", "Readme.md", "readme.txt"];
    assert_eq!(extract_readme("", &files), json!({ "path": "Readme.md" }));

    let files = ["Cargo.toml", "readme.md", "README"];
    assert_eq!(extract_readme("", &files), json!({ "path": "readme.md" }));

    let files = ["Cargo.toml", "docs/README.md"];
    assert_eq!(extract_readme("", &files), Value::Null);
}

#[test]
fn matches_readme_case_insensitively() {
    let files = ["Cargo.toml", "docs/readme.md"];
    let readme = extract_readme(r#"readme = "docs/README.md""#, &files);
    assert_eq!(readme, json!({ "path": "docs/readme.md" }));

    let readme = extract_readme("readme = true", &["Cargo.toml", "Readme.md"]);
    assert_eq!(readme, json!({ "path": "Readme.md" }));

    let files = ["Cargo.toml", "README.md", "readme.md"];
    let readme = extract_readme(r#"readme = "readme.md""#, &files);
    assert_eq!(readme, json!({ "path": "readme.md" }));
}

fn exact_readme_error(readme: &str, files: &[&str]) -> Option<String> {
    let mut manifest = Manifest::from_str(&readme_manifest(readme)).unwrap();
    let metadata = NotableFiles::extract(&mut manifest, files.iter().copied()).unwrap();
    let result = metadata.require_exact_readme(&manifest);
    result.err().map(|error| error.to_string())
}

#[test]
fn accepts_exact_readme() {
    let files = ["Cargo.toml", "README.md", "readme.md", "docs/README.md"];
    let readmes = [
        r#"readme = "README.md""#,
        r#"readme = "./README.md""#,
        r#"readme = "docs/README.md""#,
        "readme = true",
    ];

    for readme in readmes {
        assert_eq!(exact_readme_error(readme, &files), None, "{readme}");
    }
}

#[test]
fn ignores_undeclared_readme() {
    let files = ["Cargo.toml", "readme.md"];
    for readme in ["", "readme = false"] {
        assert_eq!(exact_readme_error(readme, &files), None, "{readme}");
    }
}

#[test]
fn leaves_missing_readme_to_require_existing_sources() {
    let files = ["Cargo.toml"];
    for readme in [r#"readme = "README.md""#, r#"readme = "../README.md""#] {
        assert_eq!(exact_readme_error(readme, &files), None, "{readme}");
    }
}

#[test]
fn rejects_readme_case_mismatch() {
    let files = ["Cargo.toml", "Readme.md"];
    let error = exact_readme_error(r#"readme = "README.md""#, &files).unwrap();
    assert_snapshot!(error, @"README source file `README.md` only exists as `Readme.md` in the package");

    let files = ["Cargo.toml", "readme.md"];
    let error = exact_readme_error("readme = true", &files).unwrap();
    assert_snapshot!(error, @"README source file `README.md` only exists as `readme.md` in the package");

    let files = ["Cargo.toml", "Docs/README.md"];
    let error = exact_readme_error(r#"readme = "./docs/README.md""#, &files).unwrap();
    assert_snapshot!(error, @"README source file `docs/README.md` only exists as `Docs/README.md` in the package");
}

fn extract_changelog(files: &[&str]) -> Value {
    let manifest = r#"
        [package]
        name = "target-demo"
        version = "1.0.0"
        "#;

    let metadata = extract(manifest, files).unwrap();
    to_json(metadata.changelog)
}

#[test]
fn detects_changelog() {
    let files = ["Cargo.toml", "CHANGELOG.md"];
    assert_eq!(extract_changelog(&files), json!({ "path": "CHANGELOG.md" }));

    let files = ["Cargo.toml", "changelog.md"];
    assert_eq!(extract_changelog(&files), json!({ "path": "changelog.md" }));

    let files = ["Cargo.toml", "changelog.md", "Changelog.md"];
    assert_eq!(extract_changelog(&files), json!({ "path": "Changelog.md" }));

    let files = ["Cargo.toml", "docs/CHANGELOG.md"];
    assert_eq!(extract_changelog(&files), Value::Null);

    let files = ["Cargo.toml", "CHANGELOG", "CHANGES.md"];
    assert_eq!(extract_changelog(&files), Value::Null);
}
