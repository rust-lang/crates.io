use crate::util::{RequestHelper, TestApp};
use claims::assert_ok;
use crates_io::models::ApiToken;
use crates_io::models::token::{CrateScope, EndpointScope};
use crates_io::schema::api_tokens;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use insta::assert_snapshot;

#[tokio::test(flavor = "multi_thread")]
async fn revoke_current_token_success() {
    let (app, _, user, token) = TestApp::init().with_token().await;
    let mut conn = app.db_conn().await;

    // Ensure that the token currently exists in the database

    let tokens: Vec<ApiToken> = assert_ok!(
        ApiToken::belonging_to(user.as_model())
            .select(ApiToken::as_select())
            .filter(api_tokens::revoked.eq(false))
            .load(&mut conn)
            .await
    );
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].name, token.as_model().name);

    // Revoke the token
    let response = token.delete::<()>("/api/v1/tokens/current").await;
    assert_snapshot!(response.status(), @"204 No Content");

    // Ensure that the token was removed from the database

    let tokens: Vec<ApiToken> = assert_ok!(
        ApiToken::belonging_to(user.as_model())
            .select(ApiToken::as_select())
            .filter(api_tokens::revoked.eq(false))
            .load(&mut conn)
            .await
    );
    assert_eq!(tokens.len(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn revoke_current_token_with_endpoint_scope() {
    let scopes = Some(vec![EndpointScope::PublishUpdate]);
    let (app, _, _, token) = TestApp::init().with_scoped_token(None, scopes).await;
    let mut conn = app.db_conn().await;

    let response = token.delete::<()>("/api/v1/tokens/current").await;
    assert_snapshot!(response.status(), @"403 Forbidden");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"this token does not have the required permissions to perform this action"}]}"#);

    let query = api_tokens::table.find(token.as_model().id);
    let revoked: bool = assert_ok!(query.select(api_tokens::revoked).first(&mut conn).await);
    assert!(!revoked);
}

#[tokio::test(flavor = "multi_thread")]
async fn revoke_current_token_with_endpoint_and_crate_scopes() {
    let foo = Some(vec![CrateScope::try_from("foo*").unwrap()]);
    let scopes = Some(vec![EndpointScope::PublishUpdate]);
    let (app, _, _, token) = TestApp::init().with_scoped_token(foo, scopes).await;
    let mut conn = app.db_conn().await;

    let response = token.delete::<()>("/api/v1/tokens/current").await;
    assert_snapshot!(response.status(), @"403 Forbidden");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"this token does not have the required permissions to perform this action"}]}"#);

    let query = api_tokens::table.find(token.as_model().id);
    let revoked: bool = assert_ok!(query.select(api_tokens::revoked).first(&mut conn).await);
    assert!(!revoked);
}

#[tokio::test(flavor = "multi_thread")]
async fn revoke_current_token_without_auth() {
    let (_, anon) = TestApp::init().empty().await;

    let response = anon.delete::<()>("/api/v1/tokens/current").await;
    assert_snapshot!(response.status(), @"403 Forbidden");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"this action requires authentication"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn revoke_current_token_with_cookie_user() {
    let (app, _, user, token) = TestApp::init().with_token().await;
    let mut conn = app.db_conn().await;

    // Ensure that the token currently exists in the database

    let tokens: Vec<ApiToken> = assert_ok!(
        ApiToken::belonging_to(user.as_model())
            .select(ApiToken::as_select())
            .filter(api_tokens::revoked.eq(false))
            .load(&mut conn)
            .await
    );
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].name, token.as_model().name);

    // Revoke the token
    let response = user.delete::<()>("/api/v1/tokens/current").await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"token not provided"}]}"#);

    // Ensure that the token still exists in the database after the failed request

    let tokens: Vec<ApiToken> = assert_ok!(
        ApiToken::belonging_to(user.as_model())
            .select(ApiToken::as_select())
            .filter(api_tokens::revoked.eq(false))
            .load(&mut conn)
            .await
    );
    assert_eq!(tokens.len(), 1);
}
