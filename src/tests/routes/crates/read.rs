use crate::builders::{CrateBuilder, PublishBuilder, VersionBuilder};
use crate::util::{RequestHelper, TestApp};
use diesel_async::RunQueryDsl;
use http::StatusCode;
use insta::{assert_json_snapshot, assert_snapshot};

#[tokio::test(flavor = "multi_thread")]
async fn show() {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    use crates_io::schema::versions;
    use diesel::{ExpressionMethods, update};

    CrateBuilder::new("foo_show", user.id)
        .description("description")
        .documentation("https://example.com")
        .homepage("http://example.com")
        .version(VersionBuilder::new("1.0.0"))
        .version(VersionBuilder::new("0.5.0"))
        .version(VersionBuilder::new("0.5.1"))
        .keyword("kw1")
        .downloads(20)
        .recent_downloads(10)
        .expect_build(&mut conn)
        .await;

    // Make version 1.0.0 mimic a version published before we started recording who published
    // versions
    let none: Option<i32> = None;
    update(versions::table)
        .filter(versions::num.eq("1.0.0"))
        .set(versions::published_by.eq(none))
        .execute(&mut conn)
        .await
        .unwrap();

    let response = anon.get::<()>("/api/v1/crates/foo_show").await;
    assert_snapshot!(response.status(), @"200 OK");
    assert_json_snapshot!(response.json(), {
        ".crate.created_at" => "[datetime]",
        ".crate.updated_at" => "[datetime]",
        ".keywords[].created_at" => "[datetime]",
        ".versions[].created_at" => "[datetime]",
        ".versions[].updated_at" => "[datetime]",
        ".versions[].published_by.created_at" => "[datetime]",
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn show_minimal() {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    CrateBuilder::new("foo_show_minimal", user.id)
        .description("description")
        .documentation("https://example.com")
        .homepage("http://example.com")
        .version(VersionBuilder::new("1.0.0"))
        .version(VersionBuilder::new("0.5.0"))
        .version(VersionBuilder::new("0.5.1"))
        .keyword("kw1")
        .downloads(20)
        .recent_downloads(10)
        .expect_build(&mut conn)
        .await;

    let response = anon
        .get::<()>("/api/v1/crates/foo_show_minimal?include=")
        .await;
    assert_snapshot!(response.status(), @"200 OK");
    assert_json_snapshot!(response.json(), {
        ".crate.created_at" => "[datetime]",
        ".crate.updated_at" => "[datetime]",
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn show_all_yanked() {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    CrateBuilder::new("foo_show", user.id)
        .description("description")
        .documentation("https://example.com")
        .homepage("http://example.com")
        .version(VersionBuilder::new("1.0.0").yanked(true))
        .version(VersionBuilder::new("0.5.0").yanked(true))
        .keyword("kw1")
        .downloads(20)
        .recent_downloads(10)
        .expect_build(&mut conn)
        .await;

    let response = anon.get::<()>("/api/v1/crates/foo_show").await;
    assert_snapshot!(response.status(), @"200 OK");
    assert_json_snapshot!(response.json(), {
        ".crate.created_at" => "[datetime]",
        ".crate.updated_at" => "[datetime]",
        ".keywords[].created_at" => "[datetime]",
        ".versions[].created_at" => "[datetime]",
        ".versions[].updated_at" => "[datetime]",
        ".versions[].published_by.created_at" => "[datetime]",
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn test_missing() {
    let (_, anon) = TestApp::init().empty().await;

    let response = anon.get::<()>("/api/v1/crates/missing").await;
    assert_snapshot!(response.status(), @"404 Not Found");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"crate `missing` does not exist"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_null_byte_in_name() {
    let (_, anon) = TestApp::init().empty().await;

    // A crate name with a null byte can never exist, so instead of letting the
    // request fail with a database encoding error it should be treated as a
    // regular "not found" response.
    let response = anon.get::<()>("/api/v1/crates/foo%00bar").await;
    assert_snapshot!(response.status(), @"404 Not Found");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"crate `foo\u0000bar` does not exist"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn version_size() {
    let (_, _, user) = TestApp::full().with_user().await;

    let crate_to_publish = PublishBuilder::new("foo_version_size", "1.0.0");
    user.publish_crate(crate_to_publish).await.good();

    // Add a file to version 2 so that it's a different size than version 1
    let crate_to_publish = PublishBuilder::new("foo_version_size", "2.0.0")
        .add_file("foo_version_size-2.0.0/big", "a");
    user.publish_crate(crate_to_publish).await.good();

    let crate_json = user.show_crate("foo_version_size").await;

    let version1 = crate_json
        .versions
        .as_ref()
        .unwrap()
        .iter()
        .find(|v| v.num == "1.0.0")
        .expect("Could not find v1.0.0");
    assert_eq!(version1.crate_size, 160);

    let version2 = crate_json
        .versions
        .as_ref()
        .unwrap()
        .iter()
        .find(|v| v.num == "2.0.0")
        .expect("Could not find v2.0.0");
    assert_eq!(version2.crate_size, 192);
}

#[tokio::test(flavor = "multi_thread")]
async fn block_bad_documentation_url() {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    CrateBuilder::new("foo_bad_doc_url", user.id)
        .documentation("http://rust-ci.org/foo/foo_bad_doc_url/doc/foo_bad_doc_url/")
        .expect_build(&mut conn)
        .await;

    let json = anon.show_crate("foo_bad_doc_url").await;
    assert_eq!(json.krate.documentation, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_new_name() {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;

    CrateBuilder::new("new", user.as_model().id)
        .expect_build(&mut conn)
        .await;

    let response = anon.get::<()>("/api/v1/crates/new?include=").await;
    assert_snapshot!(response.status(), @"200 OK");
    assert_json_snapshot!(response.json(), {
        ".crate.created_at" => "[datetime]",
        ".crate.updated_at" => "[datetime]",
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn test_include_default_version() {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    CrateBuilder::new("foo_default_version", user.id)
        .description("description")
        .documentation("https://example.com")
        .homepage("http://example.com")
        .version(VersionBuilder::new("1.0.0").yanked(true))
        .version(VersionBuilder::new("0.5.0"))
        .version(VersionBuilder::new("0.5.1"))
        .keyword("kw1")
        .downloads(20)
        .recent_downloads(10)
        .expect_build(&mut conn)
        .await;

    let response = anon
        .get::<()>("/api/v1/crates/foo_default_version?include=default_version")
        .await;
    assert_snapshot!(response.status(), @"200 OK");
    assert_json_snapshot!(response.json(), {
        ".crate.created_at" => "[datetime]",
        ".crate.updated_at" => "[datetime]",
        ".versions[].created_at" => "[datetime]",
        ".versions[].updated_at" => "[datetime]",
        ".versions[].published_by.created_at" => "[datetime]",
    });

    let resp_versions = anon
        .get::<()>("/api/v1/crates/foo_default_version?include=versions")
        .await;
    let resp_both = anon
        .get::<()>("/api/v1/crates/foo_default_version?include=versions,default_version")
        .await;
    assert_eq!(resp_versions.status(), StatusCode::OK);
    assert_eq!(resp_both.status(), StatusCode::OK);
    assert_eq!(resp_versions.json(), resp_both.json());
}

#[tokio::test(flavor = "multi_thread")]
async fn test_top_versions() {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;

    CrateBuilder::new("foo_top_versions", user.as_model().id)
        .version(VersionBuilder::new("3.0.0").yanked(true))
        .version(VersionBuilder::new("2.0.0-beta.1"))
        .version(VersionBuilder::new("1.0.0"))
        .version(VersionBuilder::new("0.5.1"))
        .expect_build(&mut conn)
        .await;

    let top_versions = async |query: &str| {
        let url = format!("/api/v1/crates/foo_top_versions{query}");
        let response = anon.get::<()>(&url).await;
        assert_eq!(response.status(), StatusCode::OK);
        let json = response.json();
        let krate = &json["crate"];
        format!(
            "max: {}, newest: {}, max_stable: {}",
            krate["max_version"], krate["newest_version"], krate["max_stable_version"]
        )
    };

    assert_snapshot!(top_versions("").await, @r#"max: "2.0.0-beta.1", newest: "0.5.1", max_stable: "1.0.0""#);
    assert_snapshot!(top_versions("?include=versions").await, @r#"max: "2.0.0-beta.1", newest: "0.5.1", max_stable: "1.0.0""#);
    assert_snapshot!(top_versions("?include=").await, @r#"max: "2.0.0-beta.1", newest: "0.5.1", max_stable: "1.0.0""#);
    assert_snapshot!(top_versions("?include=default_version").await, @r#"max: "2.0.0-beta.1", newest: "0.5.1", max_stable: "1.0.0""#);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_top_versions_all_yanked() {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;

    CrateBuilder::new("foo_all_yanked", user.as_model().id)
        .version(VersionBuilder::new("1.0.0").yanked(true))
        .version(VersionBuilder::new("0.5.0").yanked(true))
        .expect_build(&mut conn)
        .await;

    let url = "/api/v1/crates/foo_all_yanked?include=";
    let response = anon.get::<()>(url).await;
    assert_eq!(response.status(), StatusCode::OK);
    let json = response.json();
    assert_eq!(json["crate"]["max_version"], "0.0.0");
    assert_eq!(json["crate"]["newest_version"], "0.0.0");
    assert!(json["crate"]["max_stable_version"].is_null());
}
