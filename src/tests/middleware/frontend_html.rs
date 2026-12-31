use crate::util::{MockAnonymousUser, MockRequestExt, RequestHelper, TestApp};
use http::{Method, StatusCode, header};

async fn app_with_frontend() -> MockAnonymousUser {
    let (_, anon) = TestApp::init()
        .with_config(|config| config.frontend.serve_html = true)
        .empty()
        .await;
    anon
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_static_files_return_404() {
    let anon = app_with_frontend().await;

    for path in ["/_app/immutable/chunks/missing.js", "/assets/missing.png"] {
        for accept in ["*/*", "text/html"] {
            let mut request = anon.request_builder(Method::GET, path);
            request.header(header::ACCEPT, accept);

            let response = anon.run::<()>(request).await;
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path} {accept}");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn post_requests_to_pages_are_rejected() {
    let anon = app_with_frontend().await;

    let mut request = anon.request_builder(Method::POST, "/crates/foo");
    request.header(header::ACCEPT, "text/html");
    let response = anon.run::<()>(request).await;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

    let mut request = anon.request_builder(Method::POST, "/crates/foo");
    request.header(header::ACCEPT, "*/*");
    let response = anon.run::<()>(request).await;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}
