use crate::builders::PublishBuilder;
use crate::util::insta::{any_id_redaction, id_redaction};
use crate::util::{RequestHelper, Response, TestApp};
use crates_io::schema::versions;
use crates_io::views::GoodCrate;
use crates_io_database::models::VersionTargetMetadata;
use diesel::QueryDsl;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use googletest::prelude::*;
use insta::{assert_json_snapshot, assert_snapshot};

async fn lib_name_in_db(conn: &mut AsyncPgConnection) -> Option<String> {
    versions::table
        .select(versions::lib_name)
        .first(conn)
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn boolean_readme() {
    // see https://github.com/rust-lang/crates.io/issues/6847

    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let response = token
        .publish_crate(PublishBuilder::new("foo", "1.0.0").custom_manifest(
            r#"[package]
            name = "foo"
            version = "1.0.0"
            description = "description"
            license = "MIT"
            rust-version = "1.69"
            readme = false"#,
        ))
        .await;
    assert_snapshot!(response.status(), @"200 OK");
    assert_json_snapshot!(response.json(), {
        ".crate.created_at" => "[datetime]",
        ".crate.updated_at" => "[datetime]",
    });

    let response = token.get::<()>("/api/v1/crates/foo/1.0.0").await;
    assert_snapshot!(response.status(), @"200 OK");
    assert_json_snapshot!(response.json(), {
        ".version.id" => any_id_redaction(),
        ".version.created_at" => "[datetime]",
        ".version.updated_at" => "[datetime]",
        ".version.published_by.created_at" => "[datetime]",
        ".version.published_by.id" => id_redaction(token.as_model().user_id),
        ".version.audit_actions[].time" => "[datetime]",
        ".version.audit_actions[].user.created_at" => "[datetime]",
        ".version.audit_actions[].user.id" => id_redaction(token.as_model().user_id),
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_manifest() {
    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let response = token
        .publish_crate(PublishBuilder::new("foo", "1.0.0").no_manifest())
        .await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball is missing a `Cargo.toml` manifest file"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn manifest_casing() {
    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let response = token
        .publish_crate(
            PublishBuilder::new("foo", "1.0.0")
                .add_file(
                    "foo-1.0.0/CARGO.TOML",
                    "[package]\nname = \"foo\"\nversion = \"1.0.0\"\n",
                )
                .no_manifest(),
        )
        .await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball is missing a `Cargo.toml` manifest file; `CARGO.TOML` was found, but must be named `Cargo.toml` with that exact casing"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn multiple_manifests() {
    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let response = token
        .publish_crate(
            PublishBuilder::new("foo", "1.0.0")
                .add_file(
                    "foo-1.0.0/Cargo.toml",
                    "[package]\nname = \"foo\"\nversion = \"1.0.0\"\n",
                )
                .add_file(
                    "foo-1.0.0/cargo.toml",
                    "[package]\nname = \"foo\"\nversion = \"1.0.0\"\n",
                )
                .no_manifest(),
        )
        .await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball contains more than one `Cargo.toml` manifest file; found `Cargo.toml`, `cargo.toml`"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_manifest() {
    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let response = token
        .publish_crate(PublishBuilder::new("foo", "1.0.0").custom_manifest(""))
        .await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"failed to parse `Cargo.toml` manifest file\n\nmissing field `name`\n"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_manifest_missing_name() {
    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let response = token
        .publish_crate(
            PublishBuilder::new("foo", "1.0.0").custom_manifest("[package]\nversion = \"1.0.0\""),
        )
        .await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"failed to parse `Cargo.toml` manifest file\n\nTOML parse error at line 1, column 1\n  |\n1 | [package]\n  | ^^^^^^^^^\nmissing field `name`\n"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_manifest_missing_version() {
    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let response = token
        .publish_crate(
            PublishBuilder::new("foo", "1.0.0").custom_manifest("[package]\nname = \"foo\""),
        )
        .await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"failed to parse `Cargo.toml` manifest file\n\nmissing field `version`"}]}"#);
}

async fn publish_manifest(manifest: &'static str) -> Response<GoodCrate> {
    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;
    token
        .publish_crate(PublishBuilder::new("foo", "1.0.0").custom_manifest(manifest))
        .await
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_manifest_missing_library_path() {
    let manifest = r#"[package]
name = "foo"
version = "1.0.0"
description = "description"
license = "MIT"

[lib]
"#;

    let response = publish_manifest(manifest).await;

    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"failed to parse `Cargo.toml` manifest file\n\ncan't find library, rename file to `src/lib.rs` or specify lib.path"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_build_script() {
    let manifest = r#"[package]
name = "foo"
version = "1.0.0"
description = "description"
license = "MIT"
build = "build.rs"
"#;

    let response = publish_manifest(manifest).await;

    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"build script source file `build.rs` is missing from the package"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_library_source() {
    let manifest = r#"[package]
name = "foo"
version = "1.0.0"
description = "description"
license = "MIT"

[lib]
path = "src/lib.rs"
"#;

    let response = publish_manifest(manifest).await;

    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"library target `foo` source file `src/lib.rs` is missing from the package"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_binary_source() {
    let manifest = r#"[package]
name = "foo"
version = "1.0.0"
description = "description"
license = "MIT"

[[bin]]
name = "tool"
path = "src/bin/tool.rs"
"#;

    let response = publish_manifest(manifest).await;

    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"binary target `tool` source file `src/bin/tool.rs` is missing from the package"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_readme() {
    let manifest = r#"[package]
name = "foo"
version = "1.0.0"
description = "description"
license = "MIT"
readme = "README.md"
"#;

    let response = publish_manifest(manifest).await;

    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"README source file `README.md` is missing from the package"}]}"#);
}

async fn publish_with_readme(manifest: &'static str, path: &str) -> Response<GoodCrate> {
    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;
    let crate_to_publish = PublishBuilder::new("foo", "1.0.0")
        .custom_manifest(manifest)
        .add_file(format!("foo-1.0.0/{path}"), "");
    token.publish_crate(crate_to_publish).await
}

#[tokio::test(flavor = "multi_thread")]
async fn declared_readme() {
    let (app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let manifest = r#"[package]
name = "foo"
version = "1.0.0"
description = "description"
license = "MIT"
readme = "./docs/README.md"
"#;

    let crate_to_publish = PublishBuilder::new("foo", "1.0.0")
        .custom_manifest(manifest)
        .add_file("foo-1.0.0/docs/README.md", "");
    let response = token.publish_crate(crate_to_publish).await;
    assert_snapshot!(response.status(), @"200 OK");

    let mut conn = app.db_conn().await;
    let metadata = versions::table
        .select(versions::target_metadata)
        .first::<Option<VersionTargetMetadata>>(&mut conn)
        .await
        .unwrap()
        .unwrap();
    assert_json_snapshot!(metadata.0, @r#"
    {
      "readme": {
        "path": "docs/README.md"
      }
    }
    "#);
}

#[tokio::test(flavor = "multi_thread")]
async fn readme_case_mismatch() {
    let manifest = r#"[package]
name = "foo"
version = "1.0.0"
description = "description"
license = "MIT"
readme = "README.md"
"#;

    let response = publish_with_readme(manifest, "Readme.md").await;

    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"README source file `README.md` only exists as `Readme.md` in the package"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn default_readme_case_mismatch() {
    let manifest = r#"[package]
name = "foo"
version = "1.0.0"
description = "description"
license = "MIT"
"#;

    let response = publish_with_readme(manifest, "readme.md").await;

    assert_snapshot!(response.status(), @"200 OK");
}

#[tokio::test(flavor = "multi_thread")]
async fn readme_outside_package() {
    let manifest = r#"[package]
name = "foo"
version = "1.0.0"
description = "description"
license = "MIT"
readme = "../README.md"
"#;

    let response = publish_manifest(manifest).await;

    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"README source file `../README.md` is missing from the package"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn name_mismatch() {
    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let response =
        token.publish_crate(PublishBuilder::new("foo", "1.0.0").custom_manifest(
            "[package]\nname = \"bar\"\nversion = \"1.0.0\"\ndescription = \"description\"\nlicense = \"MIT\"\n",
        )).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"metadata name `foo` does not match manifest name `bar`"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn version_mismatch() {
    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let response =
        token.publish_crate(PublishBuilder::new("foo", "1.0.0").custom_manifest(
            "[package]\nname = \"foo\"\nversion = \"2.0.0\"\ndescription = \"description\"\nlicense = \"MIT\"\n",
        )).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"metadata version `1.0.0` does not match manifest version `2.0.0`"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_rust_version() {
    let (_app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let response =
        token.publish_crate(PublishBuilder::new("foo", "1.0.0").custom_manifest(
            "[package]\nname = \"foo\"\nversion = \"1.0.0\"\ndescription = \"description\"\nlicense = \"MIT\"\nrust-version = \"\"\n",
        )).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"failed to parse `Cargo.toml` manifest file\n\ninvalid `rust-version` value"}]}"#);

    let response = token.publish_crate(PublishBuilder::new("foo", "1.0.0").custom_manifest(
        "[package]\nname = \"foo\"\nversion = \"1.0.0\"\ndescription = \"description\"\nlicense = \"MIT\"\nrust-version = \"1.0.0-beta.2\"\n",
    )).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"failed to parse `Cargo.toml` manifest file\n\ninvalid `rust-version` value"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_lib_and_bin_crate() {
    let (app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let publish_builder = PublishBuilder::new("foo", "1.0.0")
        .add_file("foo-1.0.0/src/lib.rs", "pub fn foo() {}")
        .add_file("foo-1.0.0/src/main.rs", "fn main() {}")
        .add_file("foo-1.0.0/src/bin/bar.rs", "fn main() {}");

    let response = token.publish_crate(publish_builder).await;
    assert_snapshot!(response.status(), @"200 OK");
    assert_json_snapshot!(response.json(), {
        ".crate.created_at" => "[datetime]",
        ".crate.updated_at" => "[datetime]",
    });

    let response = token.get::<()>("/api/v1/crates/foo/1.0.0").await;
    assert_snapshot!(response.status(), @"200 OK");
    assert_json_snapshot!(response.json(), {
        ".version.id" => any_id_redaction(),
        ".version.created_at" => "[datetime]",
        ".version.updated_at" => "[datetime]",
        ".version.published_by.created_at" => "[datetime]",
        ".version.published_by.id" => id_redaction(token.as_model().user_id),
        ".version.audit_actions[].time" => "[datetime]",
        ".version.audit_actions[].user.created_at" => "[datetime]",
        ".version.audit_actions[].user.id" => id_redaction(token.as_model().user_id),
    });

    let mut conn = app.db_conn().await;
    assert_eq!(lib_name_in_db(&mut conn).await.as_deref(), Some("foo"));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_lib_name_hyphenated_crate() {
    let (app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let publish_builder = PublishBuilder::new("foo-bar", "1.0.0")
        .add_file("foo-bar-1.0.0/src/lib.rs", "pub fn foo() {}");

    let response = token.publish_crate(publish_builder).await;
    assert_snapshot!(response.status(), @"200 OK");

    let mut conn = app.db_conn().await;
    assert_eq!(lib_name_in_db(&mut conn).await.as_deref(), Some("foo_bar"));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_lib_name_custom() {
    let (app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let publish_builder = PublishBuilder::new("foo", "1.0.0")
        .custom_manifest(
            r#"[package]
name = "foo"
version = "1.0.0"
description = "description"
license = "MIT"

[lib]
name = "my_lib"
"#,
        )
        .add_file("foo-1.0.0/src/lib.rs", "pub fn foo() {}");

    let response = token.publish_crate(publish_builder).await;
    assert_snapshot!(response.status(), @"200 OK");

    let mut conn = app.db_conn().await;
    assert_eq!(lib_name_in_db(&mut conn).await.as_deref(), Some("my_lib"));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_lib_name_bin_only() {
    let (app, _anon, _cookie, token) = TestApp::full().with_token().await;

    let publish_builder =
        PublishBuilder::new("foo", "1.0.0").add_file("foo-1.0.0/src/main.rs", "fn main() {}");

    let response = token.publish_crate(publish_builder).await;
    assert_snapshot!(response.status(), @"200 OK");

    let mut conn = app.db_conn().await;
    assert_eq!(lib_name_in_db(&mut conn).await, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn nul_in_manifest_fields() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let response = token
        .publish_crate(PublishBuilder::new("foo", "1.0.0").custom_manifest(
            r#"[package]
            name = "foo"
            version = "1.0.0"
            description = "description\u0000"
            license = "MIT"
            homepage = "https://example.com/\u0000"
            documentation = "https://example.com/\u0000"
            repository = "https://example.com/\u0000"
            links = "foo\u0000"
            categories = ["cat\u0000"]"#,
        ))
        .await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"the following `Cargo.toml` fields must not contain NUL characters: description, homepage, documentation, repository, links, categories"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}
