use crate::builders::{CrateBuilder, VersionBuilder};
use crate::util::{RequestHelper, TestApp};
use crates_io::models::{NewVersionOwnerAction, Version, VersionAction};
use crates_io::schema::versions;
use crates_io::views::EncodableVersion;
use diesel::{prelude::*, update};
use diesel_async::RunQueryDsl;
use googletest::prelude::*;
use insta::{assert_json_snapshot, assert_snapshot};
use jiff::Timestamp;
use jiff::civil::date;
use jiff::tz::Offset;
use serde::Deserialize;
use serde_json::json;

#[tokio::test(flavor = "multi_thread")]
async fn versions() -> anyhow::Result<()> {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    CrateBuilder::new("foo_versions", user.id)
        .version("0.5.1")
        .version(VersionBuilder::new("1.0.0").rust_version("1.64"))
        .version("0.5.0")
        .expect_build(&mut conn)
        .await;

    let published_version = versions::table
        .filter(versions::num.eq("0.5.1"))
        .select(Version::as_select())
        .first(&mut conn)
        .await?;
    NewVersionOwnerAction::builder()
        .version_id(published_version.id)
        .user_id(user.id)
        .action(VersionAction::Publish)
        .build()
        .insert(&conn)
        .await?;

    // Make version 1.0.0 mimic a version published before we started recording who published
    // versions
    let none: Option<i32> = None;
    update(versions::table)
        .filter(versions::num.eq("1.0.0"))
        .set(versions::published_by.eq(none))
        .execute(&mut conn)
        .await?;

    let response = anon.get::<()>("/api/v1/crates/foo_versions/versions").await;
    assert_snapshot!(response.status(), @"200 OK");
    assert_json_snapshot!(response.json(), {
        ".versions[].created_at" => "[datetime]",
        ".versions[].updated_at" => "[datetime]",
        ".versions[].published_by.created_at" => "[datetime]",
        ".versions[].audit_actions[].time" => "[datetime]",
        ".versions[].audit_actions[].user.created_at" => "[datetime]",
    });

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_unknown_crate() {
    let (_, anon) = TestApp::init().empty().await;

    let response = anon.get::<()>("/api/v1/crates/unknown/versions").await;
    assert_snapshot!(response.status(), @"404 Not Found");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"crate `unknown` does not exist"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_sorting() -> anyhow::Result<()> {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;

    let user = user.as_model();
    let versions = [
        "1.0.0-alpha",
        "2.0.0-alpha",
        "1.0.0-beta",
        "1.0.0-alpha.1",
        "1.0.0-beta.2",
        "1.0.0-alpha.beta",
        "1.0.0-beta.11",
        "1.0.0-rc.1",
        "1.0.0",
    ];

    let mut builder = CrateBuilder::new("foo_versions", user.id);
    for (day, version) in (1..).zip(versions) {
        builder = builder.version(VersionBuilder::new(version).created_at(published(day)));
    }
    builder.expect_build(&mut conn).await;
    // Make version 1.0.0-beta.2 and 1.0.0-alpha.beta mimic versions created at same time,
    // but 1.0.0-alpha.beta owns larger id number
    let versions_aliased = diesel::alias!(versions as versions_aliased);
    let created_at_by_num = |num: &str| {
        versions_aliased
            .filter(versions_aliased.field(versions::num).eq(num.to_owned()))
            .select(versions_aliased.field(versions::created_at))
            .single_value()
    };
    update(versions::table)
        .filter(versions::num.eq("1.0.0-beta.2"))
        .set(versions::created_at.eq(created_at_by_num("1.0.0-alpha.beta").assume_not_null()))
        .execute(&mut conn)
        .await?;

    // An additional crate to guarantee the accuracy of the response dataset and its total
    CrateBuilder::new("bar_versions", user.id)
        .version("0.0.1")
        .expect_build(&mut conn)
        .await;

    let expects = [
        "2.0.0-alpha",
        "1.0.0",
        "1.0.0-rc.1",
        "1.0.0-beta.11",
        "1.0.0-beta.2",
        "1.0.0-beta",
        "1.0.0-alpha.beta",
        "1.0.0-alpha.1",
        "1.0.0-alpha",
    ];
    let release_tracks = Some(json!({
        "2": {
            "highest": "2.0.0-alpha",
            "yanked": false,
            "count": 1,
            "first_published": "2025-01-02T00:00:00Z",
            "last_published": "2025-01-02T00:00:00Z"
        },
        "1": {
            "highest": "1.0.0",
            "yanked": false,
            "count": 8,
            "first_published": "2025-01-01T00:00:00Z",
            "last_published": "2025-01-09T00:00:00Z"
        }
    }));

    // Sort by semver
    let url = "/api/v1/crates/foo_versions/versions?sort=semver";
    for (url, release_tracks) in [
        (url, None),
        (
            &format!("{url}&include=release_tracks"),
            release_tracks.as_ref(),
        ),
    ] {
        let json: AllVersions = anon.get(url).await.good();
        assert_eq!(nums(&json.versions), expects);
        assert_eq!(json.meta.release_tracks.as_ref(), release_tracks);
        let (resp, calls) = page_with_seek(&anon, url).await;
        for (json, expect) in resp.iter().zip(expects) {
            assert_eq!(json.versions[0].num, expect);
            assert_eq!(json.meta.total as usize, expects.len());
            assert_eq!(json.meta.release_tracks.as_ref(), release_tracks);
        }
        assert_eq!(calls as usize, expects.len() + 1);
    }

    // Sort by date
    let url = "/api/v1/crates/foo_versions/versions?sort=date";
    for (url, release_tracks) in [
        (url, None),
        (
            &format!("{url}&include=release_tracks"),
            release_tracks.as_ref(),
        ),
    ] {
        let json: AllVersions = anon.get(url).await.good();
        let expects = versions.iter().cloned().rev().collect::<Vec<_>>();
        assert_eq!(nums(&json.versions), expects);
        assert_eq!(json.meta.release_tracks.as_ref(), release_tracks);
        let (resp, calls) = page_with_seek(&anon, url).await;
        for (json, expect) in resp.iter().zip(&expects) {
            assert_eq!(json.versions[0].num, *expect);
            assert_eq!(json.meta.total as usize, expects.len());
            assert_eq!(json.meta.release_tracks.as_ref(), release_tracks);
        }
        assert_eq!(calls as usize, expects.len() + 1);
    }

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn release_tracks_without_stable_non_yanked_versions() -> anyhow::Result<()> {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    CrateBuilder::new("foo_versions", user.id)
        .version(VersionBuilder::new("0.10.0").created_at(published(1)))
        .version(
            VersionBuilder::new("0.10.1")
                .yanked(true)
                .created_at(published(2)),
        )
        .version(
            VersionBuilder::new("0.11.0")
                .yanked(true)
                .created_at(published(3)),
        )
        .version(
            VersionBuilder::new("0.11.1")
                .yanked(true)
                .created_at(published(4)),
        )
        .version(VersionBuilder::new("1.0.0").created_at(published(5)))
        .version(VersionBuilder::new("1.1.0-beta.1").created_at(published(6)))
        .version(VersionBuilder::new("2.0.0-alpha.1").created_at(published(7)))
        .version(VersionBuilder::new("2.0.0-beta.1").created_at(published(8)))
        .version(VersionBuilder::new("3.0.0-rc.1").created_at(published(9)))
        .version(
            VersionBuilder::new("3.0.0")
                .yanked(true)
                .created_at(published(10)),
        )
        .expect_build(&mut conn)
        .await;

    let url = "/api/v1/crates/foo_versions/versions";
    for query in [
        "include=release_tracks",
        "include=release_tracks&sort=date",
        "include=release_tracks&per_page=1",
        "include=release_tracks&per_page=1&sort=date",
    ] {
        let json: VersionList = anon.get_with_query(url, query).await.good();
        let release_tracks = json!({
            "3": {
                "highest": "3.0.0-rc.1",
                "yanked": false,
                "count": 2,
                "first_published": "2025-01-09T00:00:00Z",
                "last_published": "2025-01-10T00:00:00Z"
            },
            "2": {
                "highest": "2.0.0-beta.1",
                "yanked": false,
                "count": 2,
                "first_published": "2025-01-07T00:00:00Z",
                "last_published": "2025-01-08T00:00:00Z"
            },
            "1": {
                "highest": "1.0.0",
                "yanked": false,
                "count": 2,
                "first_published": "2025-01-05T00:00:00Z",
                "last_published": "2025-01-06T00:00:00Z"
            },
            "0.11": {
                "highest": "0.11.1",
                "yanked": true,
                "count": 2,
                "first_published": "2025-01-03T00:00:00Z",
                "last_published": "2025-01-04T00:00:00Z"
            },
            "0.10": {
                "highest": "0.10.0",
                "yanked": false,
                "count": 2,
                "first_published": "2025-01-01T00:00:00Z",
                "last_published": "2025-01-02T00:00:00Z"
            }
        });
        assert_eq!(json.meta.release_tracks, Some(release_tracks), "{query}");
    }

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn release_tracks_with_nums() -> anyhow::Result<()> {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    CrateBuilder::new("foo_versions", user.id)
        .version(VersionBuilder::new("0.5.0").created_at(published(1)))
        .version(VersionBuilder::new("1.0.0").created_at(published(2)))
        .version(VersionBuilder::new("1.2.0").created_at(published(3)))
        .version(VersionBuilder::new("2.0.0").created_at(published(4)))
        .expect_build(&mut conn)
        .await;

    let expected = Some(json!({
        "2": {
            "highest": "2.0.0",
            "yanked": false,
            "count": 1,
            "first_published": "2025-01-04T00:00:00Z",
            "last_published": "2025-01-04T00:00:00Z"
        },
        "1": {
            "highest": "1.2.0",
            "yanked": false,
            "count": 2,
            "first_published": "2025-01-02T00:00:00Z",
            "last_published": "2025-01-03T00:00:00Z"
        },
        "0.5": {
            "highest": "0.5.0",
            "yanked": false,
            "count": 1,
            "first_published": "2025-01-01T00:00:00Z",
            "last_published": "2025-01-01T00:00:00Z"
        }
    }));

    let url = "/api/v1/crates/foo_versions/versions";
    for params in ["", "&sort=date", "&per_page=1", "&per_page=1&sort=date"] {
        let query = format!("nums[]=1.0.0&include=release_tracks{params}");
        let json: VersionList = anon.get_with_query(url, &query).await.good();
        assert_eq!(nums(&json.versions), ["1.0.0"], "{query}");
        assert_eq!(json.meta.release_tracks, expected, "{query}");
    }

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn multiple_ids() -> anyhow::Result<()> {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();
    let mut builder = CrateBuilder::new("foo_versions", user.id);

    let versions = [
        "2.0.0",
        "2.0.0-alpha",
        "1.0.0-alpha.beta",
        "1.0.0-beta.11",
        "1.0.0-beta",
        "1.0.0",
        "0.5.1",
        "0.5.0",
    ];
    for version in versions {
        builder = builder.version(version);
    }
    builder.expect_build(&mut conn).await;

    // Sort by semver without pagination
    let url = "/api/v1/crates/foo_versions/versions";
    let query = [
        "nums[]=0.5.1",
        "nums[]=1.0.0-alpha.beta",
        "nums[]=1.0.0-beta",
        "nums[]=2.0.0",
        "nums[]=unknown",
    ]
    .join("&");
    let json: VersionList = anon.get_with_query(url, &query).await.good();
    let expects = ["2.0.0", "1.0.0-beta", "1.0.0-alpha.beta", "0.5.1"];
    assert_eq!(nums(&json.versions), expects);
    assert!(json.meta.next_page.is_none());
    assert_eq!(json.meta.total as usize, expects.len());
    assert_eq!(json.meta.release_tracks, None);

    let (resp, calls) = page_with_seek(&anon, &format!("{url}?{query}")).await;
    for (json, expect) in resp.iter().zip(expects) {
        assert_eq!(json.versions[0].num, expect);
        assert_eq!(json.meta.total as usize, expects.len());
    }
    assert_eq!(calls as usize, expects.len() + 1);

    // Sort by date without pagination
    let query = format!("{query}&sort=date");
    let json: VersionList = anon.get_with_query(url, &query).await.good();
    let expects = ["0.5.1", "1.0.0-beta", "1.0.0-alpha.beta", "2.0.0"];
    assert_eq!(nums(&json.versions), expects);
    assert!(json.meta.next_page.is_none());
    assert_eq!(json.meta.total as usize, expects.len());
    assert_eq!(json.meta.release_tracks, None);

    let (resp, calls) = page_with_seek(&anon, &format!("{url}?{query}")).await;
    for (json, expect) in resp.iter().zip(expects) {
        assert_eq!(json.versions[0].num, expect);
        assert_eq!(json.meta.total as usize, expects.len());
    }
    assert_eq!(calls as usize, expects.len() + 1);

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn multiple_ids_without_per_page() -> anyhow::Result<()> {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    let versions = (0..=100).map(|patch| format!("1.0.{patch}"));
    let mut builder = CrateBuilder::new("foo_versions", user.id);
    for version in versions.clone() {
        builder = builder.version(version.as_str());
    }
    builder.expect_build(&mut conn).await;

    let url = "/api/v1/crates/foo_versions/versions";
    let query = versions
        .map(|version| format!("nums[]={version}"))
        .collect::<Vec<_>>()
        .join("&");
    let json: VersionList = anon.get_with_query(url, &query).await.good();
    assert_eq!(json.versions.len(), 101);
    assert_eq!(json.meta.total, 101);
    assert!(json.meta.next_page.is_none());

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_seek_based_pagination_semver_sorting() -> anyhow::Result<()> {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    CrateBuilder::new("foo_versions", user.id)
        .version(
            VersionBuilder::new("0.5.1")
                .yanked(true)
                .created_at(published(1)),
        )
        .version(
            VersionBuilder::new("1.0.0")
                .rust_version("1.64")
                .created_at(published(2)),
        )
        .version(VersionBuilder::new("0.5.0").created_at(published(3)))
        .expect_build(&mut conn)
        .await;

    // Make version 1.0.0 mimic a version published before we started recording who published
    // versions
    let none: Option<i32> = None;
    update(versions::table)
        .filter(versions::num.eq("1.0.0"))
        .set(versions::published_by.eq(none))
        .execute(&mut conn)
        .await?;

    let url = "/api/v1/crates/foo_versions/versions";
    let expects = ["1.0.0", "0.5.1", "0.5.0"];
    let release_tracks = Some(json!({
        "1": {
            "highest": "1.0.0",
            "yanked": false,
            "count": 1,
            "first_published": "2025-01-02T00:00:00Z",
            "last_published": "2025-01-02T00:00:00Z"
        },
        "0.5": {
            "highest": "0.5.0",
            "yanked": false,
            "count": 2,
            "first_published": "2025-01-01T00:00:00Z",
            "last_published": "2025-01-03T00:00:00Z"
        }
    }));

    // per_page larger than the number of versions
    let json: VersionList = anon
        .get_with_query(url, "per_page=10&sort=semver")
        .await
        .good();
    assert_eq!(nums(&json.versions), expects);
    assert_eq!(json.meta.total as usize, expects.len());
    assert_eq!(json.meta.release_tracks, None);

    let json: VersionList = anon
        .get_with_query(url, "per_page=1&sort=semver&include=release_tracks")
        .await
        .good();
    assert_eq!(nums(&json.versions), expects[0..1]);
    assert_eq!(json.meta.total as usize, expects.len());
    assert_eq!(json.meta.release_tracks, release_tracks);

    let seek = json
        .meta
        .next_page
        .map(|s| s.split_once("seek=").unwrap().1.to_owned())
        .map(|p| p.split_once('&').map(|t| t.0.to_owned()).unwrap_or(p))
        .unwrap();

    // per_page larger than the number of remain versions
    let json: VersionList = anon
        .get_with_query(url, &format!("per_page=5&sort=semver&seek={seek}"))
        .await
        .good();
    assert_eq!(nums(&json.versions), expects[1..]);
    assert!(json.meta.next_page.is_none());
    assert_eq!(json.meta.total as usize, expects.len());
    assert_eq!(json.meta.release_tracks, None);

    // per_page euqal to the number of remain versions
    let json: VersionList = anon
        .get_with_query(url, &format!("per_page=2&sort=semver&seek={seek}"))
        .await
        .good();
    assert_eq!(nums(&json.versions), expects[1..]);
    assert!(json.meta.next_page.is_some());
    assert_eq!(json.meta.total as usize, expects.len());
    assert_eq!(json.meta.release_tracks, None);

    // A decodable seek value, WyIwLjAuMCIsMTAwXQ (["0.0.0",100]), but doesn't actually exist
    let json: VersionList = anon
        .get_with_query(url, "per_page=10&sort=semver&seek=WyIwLjAuMCIsMTAwXQ")
        .await
        .good();
    assert_eq!(json.versions.len(), 0);
    assert!(json.meta.next_page.is_none());
    assert_eq!(json.meta.total, 0);
    assert_eq!(json.meta.release_tracks, None);

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_seek_based_pagination_date_sorting() -> anyhow::Result<()> {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    CrateBuilder::new("foo_versions", user.id)
        .version(
            VersionBuilder::new("0.5.1")
                .yanked(true)
                .created_at(published(1)),
        )
        .version(
            VersionBuilder::new("1.0.0")
                .rust_version("1.64")
                .created_at(published(2)),
        )
        .version(VersionBuilder::new("0.5.0").created_at(published(3)))
        .expect_build(&mut conn)
        .await;

    // Make version 1.0.0 mimic a version published before we started recording who published
    // versions
    let none: Option<i32> = None;
    update(versions::table)
        .filter(versions::num.eq("1.0.0"))
        .set(versions::published_by.eq(none))
        .execute(&mut conn)
        .await?;

    let url = "/api/v1/crates/foo_versions/versions";
    let expects = ["0.5.0", "1.0.0", "0.5.1"];
    let release_tracks = Some(json!({
        "1": {
            "highest": "1.0.0",
            "yanked": false,
            "count": 1,
            "first_published": "2025-01-02T00:00:00Z",
            "last_published": "2025-01-02T00:00:00Z"
        },
        "0.5": {
            "highest": "0.5.0",
            "yanked": false,
            "count": 2,
            "first_published": "2025-01-01T00:00:00Z",
            "last_published": "2025-01-03T00:00:00Z"
        }
    }));

    // per_page larger than the number of versions
    let json: VersionList = anon
        .get_with_query(url, "per_page=10&sort=date")
        .await
        .good();
    assert_eq!(nums(&json.versions), expects);
    assert_eq!(json.meta.total as usize, expects.len());
    assert_eq!(json.meta.release_tracks, None);

    let json: VersionList = anon
        .get_with_query(url, "per_page=1&sort=date&include=release_tracks")
        .await
        .good();
    assert_eq!(nums(&json.versions), expects[0..1]);
    assert_eq!(json.meta.total as usize, expects.len());
    assert_eq!(json.meta.release_tracks, release_tracks);

    let seek = json
        .meta
        .next_page
        .map(|s| s.split_once("seek=").unwrap().1.to_owned())
        .map(|p| p.split_once('&').map(|t| t.0.to_owned()).unwrap_or(p))
        .unwrap();

    // per_page larger than the number of remain versions
    let json: VersionList = anon
        .get_with_query(url, &format!("per_page=5&sort=date&seek={seek}"))
        .await
        .good();
    assert_eq!(nums(&json.versions), expects[1..]);
    assert!(json.meta.next_page.is_none());
    assert_eq!(json.meta.total as usize, expects.len());
    assert_eq!(json.meta.release_tracks, None);

    // per_page euqal to the number of remain versions
    let json: VersionList = anon
        .get_with_query(url, &format!("per_page=2&sort=date&seek={seek}"))
        .await
        .good();
    assert_eq!(nums(&json.versions), expects[1..]);
    assert!(json.meta.next_page.is_some());
    assert_eq!(json.meta.total as usize, expects.len());
    assert_eq!(json.meta.release_tracks, None);

    // A decodable seek value, WzE3Mjg1NjE5OTI3MzQ2NzMsNV0K ([1728561992734673,5]), but doesn't actually exist
    let json: VersionList = anon
        .get_with_query(
            url,
            "per_page=10&sort=date&seek=WzE3Mjg1NjE5OTI3MzQ2NzMsNV0K",
        )
        .await
        .good();
    assert_eq!(json.versions.len(), 0);
    assert!(json.meta.next_page.is_none());
    assert_eq!(json.meta.total, 0);
    assert_eq!(json.meta.release_tracks, None);

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_seek_parameter() {
    let (app, anon, user) = TestApp::init().with_user().await;
    let mut conn = app.db_conn().await;
    let user = user.as_model();

    CrateBuilder::new("foo_versions", user.id)
        .expect_build(&mut conn)
        .await;

    let url = "/api/v1/crates/foo_versions/versions";
    // Sort by semver
    let response = anon
        .get_with_query::<()>(url, "per_page=1&sort=semver&seek=broken")
        .await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"invalid seek parameter"}]}"#);

    // Sort by date
    let response = anon
        .get_with_query::<()>(url, "per_page=1&sort=date&seek=broken")
        .await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"invalid seek parameter"}]}"#);

    // broken seek but without per_page parameter should be ok
    // since it's not consider as seek-based pagination
    let response = anon.get_with_query::<()>(url, "seek=broken").await;
    assert_snapshot!(response.status(), @"200 OK");
}

#[derive(Debug, Deserialize)]
pub struct AllVersions {
    pub versions: Vec<EncodableVersion>,
    pub meta: ResponseMeta,
}

#[derive(Debug, Deserialize)]
pub struct VersionList {
    pub versions: Vec<EncodableVersion>,
    pub meta: ResponseMeta,
}

#[derive(Debug, Deserialize)]
pub struct ResponseMeta {
    pub total: i64,
    pub next_page: Option<String>,
    pub release_tracks: Option<serde_json::Value>,
}

fn published(day: i8) -> Timestamp {
    let midnight = date(2025, 1, day).at(0, 0, 0, 0);
    Offset::UTC.to_timestamp(midnight).unwrap()
}

fn nums(versions: &[EncodableVersion]) -> Vec<String> {
    versions.iter().map(|v| v.num.to_owned()).collect()
}

async fn page_with_seek<U: RequestHelper>(anon: &U, url: &str) -> (Vec<VersionList>, i32) {
    let (url_without_query, query) = url.split_once('?').unwrap_or((url, ""));
    let mut url = Some(format!("{url_without_query}?per_page=1&{query}"));
    let mut results = Vec::new();
    let mut calls = 0;
    while let Some(current_url) = url.take() {
        let resp: VersionList = anon.get(&current_url).await.good();
        calls += 1;
        if calls > 200 {
            panic!("potential infinite loop detected!");
        }

        if let Some(ref new_url) = resp.meta.next_page {
            assert!(new_url.contains("seek="));
            assert_that!(resp.versions, len(eq(1)));
            url = Some(format!("{url_without_query}{new_url}"));
            assert_ne!(resp.meta.total, 0)
        } else {
            assert_that!(resp.versions, is_empty());
            assert_eq!(resp.meta.total, 0)
        }
        results.push(resp);
    }
    (results, calls)
}
