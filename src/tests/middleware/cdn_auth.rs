use crate::util::{MockAnonymousUser, MockRequestExt, RequestHelper, Response, TestApp};
use crates_io::middleware::cdn_auth::X_CRATES_ORIGIN_AUTH;
use http::Method;
use insta::assert_snapshot;

const SUMMARY_URL: &str = "/api/v1/summary";
const CDN_AUTH_TOKEN: &str = "secret";
const PREVIOUS_CDN_AUTH_TOKEN: &str = "previous-secret";

async fn app_with_tokens(tokens: &[&str]) -> MockAnonymousUser {
    let tokens = tokens.iter().map(|&token| token.into()).collect();
    let (_, anon) = TestApp::init()
        .with_config(|config| config.cdn_auth_tokens = tokens)
        .empty()
        .await;
    anon
}

async fn app_with_token() -> MockAnonymousUser {
    app_with_tokens(&[CDN_AUTH_TOKEN]).await
}

async fn get_with_header(anon: &MockAnonymousUser, value: &str) -> Response<()> {
    let mut request = anon.request_builder(Method::GET, SUMMARY_URL);
    request.header(X_CRATES_ORIGIN_AUTH, value);
    anon.run(request).await
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_header_is_rejected() {
    let anon = app_with_token().await;

    let response = anon.get::<()>(SUMMARY_URL).await;
    assert_snapshot!(response.status(), @"403 Forbidden");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"Direct access to the origin server is not allowed"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_header_is_rejected() {
    let anon = app_with_token().await;

    let response = get_with_header(&anon, "wrong").await;
    assert_snapshot!(response.status(), @"403 Forbidden");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"Direct access to the origin server is not allowed"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn valid_header_is_accepted() {
    let anon = app_with_token().await;

    let response = get_with_header(&anon, CDN_AUTH_TOKEN).await;
    assert_snapshot!(response.status(), @"200 OK");
}

#[tokio::test(flavor = "multi_thread")]
async fn any_configured_token_is_accepted() {
    let anon = app_with_tokens(&[CDN_AUTH_TOKEN, PREVIOUS_CDN_AUTH_TOKEN]).await;

    let response = get_with_header(&anon, CDN_AUTH_TOKEN).await;
    assert_snapshot!(response.status(), @"200 OK");

    let response = get_with_header(&anon, PREVIOUS_CDN_AUTH_TOKEN).await;
    assert_snapshot!(response.status(), @"200 OK");

    let response = get_with_header(&anon, "wrong").await;
    assert_snapshot!(response.status(), @"403 Forbidden");
}

#[tokio::test(flavor = "multi_thread")]
async fn no_check_without_configured_token() {
    let (_, anon) = TestApp::init().empty().await;

    let response = anon.get::<()>(SUMMARY_URL).await;
    assert_snapshot!(response.status(), @"200 OK");
}
