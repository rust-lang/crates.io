use crate::builders::{CrateBuilder, VersionBuilder};
use crate::util::{MockAnonymousUser, MockRequestExt, RequestHelper, TestApp};
use crates_io::config::SharedConfig;
use http::{Method, StatusCode, header};
use insta::assert_snapshot;
use std::time::{Duration, Instant};

/// Enables the frontend pages and their database lookup. The long timeout keeps
/// the tests reliable on slow machines.
fn enable_crate_page_lookup(config: &mut SharedConfig) {
    config.frontend.serve_html = true;
    config.frontend.crate_page_lookup_timeout = Some(Duration::from_secs(10));
}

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
        .with_config(enable_crate_page_lookup)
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
        ("/crates/foo-bar/2.0.0", StatusCode::NOT_FOUND),
        ("/crates/foo-bar/2.0.0/dependencies", StatusCode::NOT_FOUND),
        // Missing crates
        ("/crates/missing", StatusCode::NOT_FOUND),
        ("/crates/missing/versions", StatusCode::NOT_FOUND),
        ("/crates/missing/1.0.0", StatusCode::NOT_FOUND),
        // Invalid crate names
        ("/crates/123", StatusCode::NOT_FOUND),
        ("/crates/foo%00", StatusCode::NOT_FOUND),
        ("/crates/foo%FF", StatusCode::NOT_FOUND),
    ];

    for (path, expected) in CASES.iter().copied() {
        let response = anon.get::<()>(path).await;
        assert_eq!(response.status(), expected, "{path}");
        assert!(response.text().contains("<!doctype html>"), "{path}");
    }

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn crate_page_without_lookup() {
    let (_, anon) = TestApp::init()
        .with_config(|config| {
            config.frontend.serve_html = true;
            config.frontend.crate_page_lookup_timeout = None;
        })
        .empty()
        .await;

    let response = anon.get::<()>("/crates/missing").await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn crate_page_with_unhealthy_database() -> anyhow::Result<()> {
    let (app, anon) = TestApp::init()
        .with_config(enable_crate_page_lookup)
        .with_chaos_proxy()
        .empty()
        .await;

    let response = anon.get::<()>("/crates/missing").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    app.primary_db_chaosproxy().break_networking()?;

    let response = anon.get::<()>("/crates/missing").await;
    assert_eq!(response.status(), StatusCode::OK);

    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn crate_page_with_exhausted_connection_pool() -> anyhow::Result<()> {
    const POOL_TIMEOUT: Duration = Duration::from_secs(20);

    let (app, anon) = TestApp::init()
        .with_config(|config| {
            config.db.primary.pool_size = 1;
            config.db.primary.connection_timeout = POOL_TIMEOUT;
            config.frontend.serve_html = true;
            config.frontend.crate_page_lookup_timeout = Some(Duration::from_millis(50));
        })
        .empty()
        .await;

    let _conn = app.as_inner().primary_database.get().await?;

    let start = Instant::now();
    let response = anon.get::<()>("/crates/missing").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(start.elapsed() < POOL_TIMEOUT);

    Ok(())
}

/// Returns the OpenGraph tags of the HTML that depend on the page.
fn og_tags(html: &str) -> &str {
    let start = html.find(r#"<meta property="og:title""#).unwrap();
    let end = html.find("<!-- ").unwrap();
    html[start..end].trim()
}

#[tokio::test(flavor = "multi_thread")]
async fn crate_page_og_tags() -> anyhow::Result<()> {
    let (app, anon, user) = TestApp::init()
        .with_config(enable_crate_page_lookup)
        .with_user()
        .await;
    let mut conn = app.db_conn().await;
    let user_id = user.as_model().id;

    CrateBuilder::new("foo-bar", user_id)
        .description(r#"A "quoted" <script>alert('hi')</script> & more"#)
        .version(VersionBuilder::new("1.0.0").description("The first version"))
        .version("2.0.0")
        .build(&mut conn)
        .await?;

    CrateBuilder::new("no-description", user_id)
        .version("1.0.0")
        .build(&mut conn)
        .await?;

    // The tags use the published name of the crate.
    let html = anon.get::<()>("/crates/FOO_bar").await.text();
    assert_snapshot!(og_tags(&html), @r#"
    <meta property="og:title" content="foo-bar" />
        <meta
          property="og:description"
          content="A &quot;quoted&quot; &lt;script&gt;alert(&#x27;hi&#x27;)&lt;&#x2f;script&gt; &amp; more"
        />
        <meta property="og:image" content="https://static.crates.io/og-images/foo-bar.png" />
    "#);

    let html = anon.get::<()>("/crates/foo-bar/versions").await.text();
    assert_snapshot!(og_tags(&html), @r#"
    <meta property="og:title" content="foo-bar" />
        <meta
          property="og:description"
          content="A &quot;quoted&quot; &lt;script&gt;alert(&#x27;hi&#x27;)&lt;&#x2f;script&gt; &amp; more"
        />
        <meta property="og:image" content="https://static.crates.io/og-images/foo-bar.png" />
    "#);

    let html = anon.get::<()>("/crates/foo-bar/1.0.0").await.text();
    assert_snapshot!(og_tags(&html), @r#"
    <meta property="og:title" content="foo-bar 1.0.0" />
        <meta
          property="og:description"
          content="The first version"
        />
        <meta property="og:image" content="https://static.crates.io/og-images/foo-bar.png" />
    "#);

    let html = anon.get::<()>("/crates/no-description").await.text();
    assert_snapshot!(og_tags(&html), @r#"
    <meta property="og:title" content="no-description" />
        <meta
          property="og:description"
          content="crates.io serves as a central registry for sharing crates, which are packages or libraries written in Rust that you can use to enhance your projects"
        />
        <meta property="og:image" content="https://static.crates.io/og-images/no-description.png" />
    "#);

    let html = anon.get::<()>("/crates/missing").await.text();
    assert_snapshot!(og_tags(&html), @r#"
    <meta property="og:title" content="crates.io: Rust Package Registry" />
        <meta
          property="og:description"
          content="crates.io serves as a central registry for sharing crates, which are packages or libraries written in Rust that you can use to enhance your projects"
        />
        <meta property="og:image" content="https://crates.io/assets/og-image.png" />
    "#);

    Ok(())
}
