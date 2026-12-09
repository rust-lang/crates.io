use crate::OkBool;
use crate::builders::{CrateBuilder, VersionBuilder};
use crate::util::{RequestHelper, TestApp};
use claims::assert_none;
use crates_io::schema::versions;
use crates_io::views::EncodableVersion;
use diesel::prelude::*;
use diesel::update;
use diesel_async::RunQueryDsl;
use googletest::prelude::*;
use insta::{assert_compact_debug_snapshot, assert_snapshot};
use serde::Deserialize;

#[derive(Deserialize)]
struct UpdatesResponse {
    versions: Vec<EncodableVersion>,
    meta: Meta,
}

#[derive(Deserialize)]
struct Meta {
    more: bool,
}

#[tokio::test(flavor = "multi_thread")]
async fn api_token_cannot_get_user_updates() {
    let (_, _, _, token) = TestApp::init().with_token().await;
    let response = token.get::<()>("/api/v1/me/updates").await;
    assert_snapshot!(response.status(), @"403 Forbidden");
}

#[tokio::test(flavor = "multi_thread")]
async fn following() {
    let (app, _, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user_model = user.as_model();
    let user_id = user_model.id;

    CrateBuilder::new("foo_fighters", user_id)
        .version(VersionBuilder::new("1.0.0"))
        .expect_build(&mut conn)
        .await;

    // Make foo_fighters's version mimic a version published before we started recording who
    // published versions
    let none: Option<i32> = None;
    update(versions::table)
        .set(versions::published_by.eq(none))
        .execute(&mut conn)
        .await
        .unwrap();

    CrateBuilder::new("bar_fighters", user_id)
        .version(VersionBuilder::new("1.0.0"))
        .expect_build(&mut conn)
        .await;

    let r: UpdatesResponse = user.get("/api/v1/me/updates").await.good();
    assert_that!(r.versions, is_empty());
    assert!(!r.meta.more);

    user.put::<OkBool>("/api/v1/crates/foo_fighters/follow", b"" as &[u8])
        .await
        .good();
    user.put::<OkBool>("/api/v1/crates/bar_fighters/follow", b"" as &[u8])
        .await
        .good();

    let r: UpdatesResponse = user.get("/api/v1/me/updates").await.good();
    assert_that!(r.versions, len(eq(2)));
    assert!(!r.meta.more);
    let foo_version = r
        .versions
        .iter()
        .find(|v| v.krate == "foo_fighters")
        .unwrap();
    assert_none!(&foo_version.published_by);
    let bar_version = r
        .versions
        .iter()
        .find(|v| v.krate == "bar_fighters")
        .unwrap();
    assert_eq!(
        bar_version.published_by.as_ref().unwrap().login,
        user_model.username
    );

    let r: UpdatesResponse = user
        .get_with_query("/api/v1/me/updates", "per_page=1")
        .await
        .good();
    assert_that!(r.versions, len(eq(1)));
    assert!(r.meta.more);

    user.delete::<OkBool>("/api/v1/crates/bar_fighters/follow")
        .await
        .good();
    let r: UpdatesResponse = user
        .get_with_query("/api/v1/me/updates", "page=2&per_page=1")
        .await
        .good();
    assert_that!(r.versions, is_empty());
    assert!(!r.meta.more);

    let response = user
        .get_with_query::<()>("/api/v1/me/updates", "page=0")
        .await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"Failed to deserialize query string: page: invalid value: integer `0`, expected a nonzero u32"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn versions_are_sorted_across_pages() {
    let (app, _, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user_id = user.as_model().id;

    let other_user = app.db_new_user("other").await;

    let version = |num, date: &str| VersionBuilder::new(num).created_at(date.parse().unwrap());

    CrateBuilder::new("foo", user_id)
        .version(version("1.0.0", "2020-01-03T00:00:00Z"))
        .version(version("2.0.0", "2020-01-01T00:00:00Z"))
        .expect_build(&mut conn)
        .await;

    CrateBuilder::new("bar", user_id)
        .version(version("1.0.0", "2020-01-02T00:00:00Z"))
        .version(version("2.0.0", "2020-01-04T00:00:00Z"))
        .expect_build(&mut conn)
        .await;

    CrateBuilder::new("unfollowed", user_id)
        .version(version("1.0.0", "2020-01-05T00:00:00Z"))
        .expect_build(&mut conn)
        .await;

    let url = "/api/v1/crates/foo/follow";
    user.put::<OkBool>(url, "").await.good();

    let url = "/api/v1/crates/bar/follow";
    user.put::<OkBool>(url, "").await.good();

    let url = "/api/v1/crates/unfollowed/follow";
    other_user.put::<OkBool>(url, "").await.good();

    let mut pages = Vec::new();
    for page in 1..=3 {
        let url = format!("/api/v1/me/updates?page={page}&per_page=2");
        let r: UpdatesResponse = user.get(&url).await.good();

        let versions = r.versions.iter().map(|v| format!("{}@{}", v.krate, v.num));
        pages.push(versions.collect::<Vec<_>>());
    }

    assert_compact_debug_snapshot!(pages, @r#"[["bar@2.0.0", "foo@1.0.0"], ["bar@1.0.0", "foo@2.0.0"], []]"#);
}
