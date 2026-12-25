//! Tests for publish requests whose crate is created or deleted by other
//! requests while the tarball is still uploading.

use crate::builders::PublishBuilder;
use crate::util::{MockTokenUser, RequestHelper, Response, TestApp};
use axum::body::{Body, Bytes};
use crates_io::models::token::EndpointScope;
use crates_io::models::{Crate, User};
use crates_io_database::models::trustpub::NewToken;
use crates_io_trustpub::access_token::AccessToken;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use futures_util::{StreamExt, stream};
use googletest::prelude::*;
use http::{Method, StatusCode};
use insta::assert_snapshot;
use jiff::{SignedDuration, Timestamp};
use secrecy::ExposeSecret;
use tokio::sync::oneshot;

const CRATE_NAME: &str = "bar";
const CRATE_URL: &str = "/api/v1/crates/bar";

/// Publishes a version of the crate and pauses the upload before the tarball.
///
/// `during_upload` runs once the server has processed the metadata and waits for
/// the tarball. The upload then continues.
async fn publish_with_paused_upload(
    client: &impl RequestHelper,
    version: &str,
    during_upload: impl Future<Output = ()>,
) -> Response<()> {
    let (json, tarball) = PublishBuilder::new(CRATE_NAME, version).build();
    let mut remaining = PublishBuilder::create_publish_body(&json, &tarball);
    let metadata = remaining.split_to(size_of::<u32>() + json.len());

    let (paused_tx, paused_rx) = oneshot::channel();
    let (resume_tx, resume_rx) = oneshot::channel::<Bytes>();

    // The second chunk is only polled once the server starts reading the tarball.
    let body = stream::iter([Ok(metadata)]).chain(stream::once(async {
        paused_tx.send(()).unwrap();
        resume_rx.await
    }));

    let request = client
        .request_builder(Method::PUT, "/api/v1/crates/new")
        .map(|_| Body::from_stream(body));

    let (response, ()) = tokio::join!(client.run(request), async {
        paused_rx.await.unwrap();
        during_upload.await;
        resume_tx.send(remaining).unwrap();
    });

    client.app().run_pending_background_jobs().await;
    response
}

/// Deletes the crate and cleans up its files in the background jobs.
async fn delete_crate(owner: &impl RequestHelper) {
    let response = owner.delete::<()>(CRATE_URL).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    owner.app().run_pending_background_jobs().await;
}

/// Returns the usernames of the crate owners, or an empty list if the crate
/// does not exist.
async fn crate_owners(app: &TestApp) -> QueryResult<Vec<String>> {
    let mut conn = app.db_conn().await;
    let krate = Crate::by_name(CRATE_NAME).first::<Crate>(&mut conn).await;
    let Some(krate) = krate.optional()? else {
        return Ok(vec![]);
    };

    let owners = User::owning(&krate, &conn).await?;
    Ok(owners.into_iter().map(|user| user.username).collect())
}

/// The owner deletes the crate while a user without any rights for it uploads a
/// new version.
#[tokio::test(flavor = "multi_thread")]
async fn test_crate_deleted_during_upload() -> anyhow::Result<()> {
    let (app, _, owner) = TestApp::full().with_user().await;
    let other_user = app.db_new_user("other").await;

    let pb = PublishBuilder::new(CRATE_NAME, "1.0.0");
    owner.publish_crate(pb).await.good();

    let during_upload = delete_crate(&owner);
    let response = publish_with_paused_upload(&other_user, "2.0.0", during_upload).await;
    assert_snapshot!(response.status(), @"409 Conflict");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"crate `bar` was deleted by another request during the upload"}]}"#);
    assert_that!(crate_owners(&app).await?, is_empty());

    Ok(())
}

/// The crate does not exist when the upload starts. Another user then creates
/// and deletes it before the upload finishes.
#[tokio::test(flavor = "multi_thread")]
async fn test_crate_created_and_deleted_during_upload() -> anyhow::Result<()> {
    let (app, _, owner) = TestApp::full().with_user().await;
    let other_user = app.db_new_user("other").await;

    let response = publish_with_paused_upload(&other_user, "2.0.0", async {
        let pb = PublishBuilder::new(CRATE_NAME, "1.0.0");
        owner.publish_crate(pb).await.good();
        delete_crate(&owner).await;
    })
    .await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_that!(response.text(), contains_substring("was recently deleted"));
    assert_that!(crate_owners(&app).await?, is_empty());

    Ok(())
}

/// The owner deletes the crate while a Trusted Publishing token uploads a new
/// version.
#[tokio::test(flavor = "multi_thread")]
async fn test_crate_deleted_during_trustpub_upload() -> anyhow::Result<()> {
    let (app, _, owner) = TestApp::full().with_user().await;
    let mut conn = app.db_conn().await;

    let pb = PublishBuilder::new(CRATE_NAME, "1.0.0");
    owner.publish_crate(pb).await.good();
    let krate: Crate = Crate::by_name(CRATE_NAME).first(&mut conn).await?;

    let token = AccessToken::generate();
    let new_token = NewToken {
        expires_at: Timestamp::now() + SignedDuration::from_mins(30),
        hashed_token: &token.sha256(),
        crate_ids: &[krate.id],
        trustpub_data: None,
    };
    new_token.insert(&conn).await?;

    let auth_header = format!("Bearer {}", token.finalize().expose_secret());
    let trustpub_client = MockTokenUser::with_auth_header(auth_header, app.clone());

    let during_upload = delete_crate(&owner);
    let response = publish_with_paused_upload(&trustpub_client, "2.0.0", during_upload).await;
    assert_snapshot!(response.status(), @"409 Conflict");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"crate `bar` was deleted by another request during the upload"}]}"#);
    assert_that!(crate_owners(&app).await?, is_empty());

    Ok(())
}

/// A user publishes the first two versions of a crate in overlapping requests.
#[tokio::test(flavor = "multi_thread")]
async fn test_crate_created_during_upload() {
    let (_app, _, user) = TestApp::full().with_user().await;

    let response = publish_with_paused_upload(&user, "2.0.0", async {
        let pb = PublishBuilder::new(CRATE_NAME, "1.0.0");
        user.publish_crate(pb).await.good();
    })
    .await;
    assert_snapshot!(response.status(), @"409 Conflict");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"crate `bar` was created by another request during the upload, please try again"}]}"#);
}

/// A token that can only create new crates publishes the first two versions of a
/// crate in overlapping requests.
#[tokio::test(flavor = "multi_thread")]
async fn test_crate_created_during_upload_with_publish_new_token() {
    let endpoint_scopes = Some(vec![EndpointScope::PublishNew]);
    let builder = TestApp::full().with_scoped_token(None, endpoint_scopes);
    let (_app, _, _, token) = builder.await;

    let response = publish_with_paused_upload(&token, "2.0.0", async {
        let pb = PublishBuilder::new(CRATE_NAME, "1.0.0");
        token.publish_crate(pb).await.good();
    })
    .await;
    assert_snapshot!(response.status(), @"409 Conflict");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"crate `bar` was created by another request during the upload, please try again"}]}"#);
}
