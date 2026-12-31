use crate::builders::CrateBuilder;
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

#[tokio::test(flavor = "multi_thread")]
async fn crate_page_status_codes() -> anyhow::Result<()> {
    let (app, anon, user) = TestApp::init()
        .with_config(|config| config.frontend.serve_html = true)
        .with_user()
        .await;
    let mut conn = app.db_conn().await;

    CrateBuilder::new("foo-bar", user.as_model().id)
        .version("1.0.0")
        .version("1.1.0+build.1")
        .build(&mut conn)
        .await?;

    const CASES: &[(&str, StatusCode)] = &[
        // Pages without a crate
        ("/", StatusCode::OK),
        ("/crates", StatusCode::OK),
        ("/crates/", StatusCode::OK),
        // Existing crate
        ("/crates/foo-bar", StatusCode::OK),
        ("/crates/foo-bar/", StatusCode::OK),
        ("/crates/FOO_bar", StatusCode::OK),
        ("/crates/foo%2Dbar", StatusCode::OK),
        // Path segments that are not versions
        ("/crates/foo-bar/versions", StatusCode::OK),
        ("/crates/foo-bar/unknown", StatusCode::OK),
        ("/crates/foo-bar/1.0", StatusCode::OK),
        // Existing versions
        ("/crates/foo-bar/1.0.0", StatusCode::OK),
        ("/crates/foo-bar/1.0.0/dependencies", StatusCode::OK),
        ("/crates/foo-bar/1.1.0+build.1", StatusCode::OK),
        ("/crates/foo-bar/1.1.0%2Bbuild.1", StatusCode::OK),
        // Missing versions
        ("/crates/foo-bar/2.0.0", StatusCode::OK),
        ("/crates/foo-bar/2.0.0/dependencies", StatusCode::OK),
        // Missing crates
        ("/crates/missing", StatusCode::OK),
        ("/crates/missing/versions", StatusCode::OK),
        ("/crates/missing/1.0.0", StatusCode::OK),
        // Invalid crate names
        ("/crates/123", StatusCode::OK),
        ("/crates/foo%00", StatusCode::OK),
        ("/crates/foo%FF", StatusCode::OK),
    ];

    for (path, expected) in CASES.iter().copied() {
        let response = anon.get::<()>(path).await;
        assert_eq!(response.status(), expected, "{path}");
        assert!(response.text().contains("<!doctype html>"), "{path}");
    }

    Ok(())
}
