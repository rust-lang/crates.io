use crate::util::{MockRequestExt, RequestHelper, TestApp};
use http::{Method, StatusCode, header};

#[tokio::test(flavor = "multi_thread")]
async fn missing_static_files_return_404() {
    let (_, anon) = TestApp::init()
        .with_config(|config| config.frontend.serve_html = true)
        .empty()
        .await;

    for path in ["/_app/immutable/chunks/missing.js", "/assets/missing.png"] {
        for accept in ["*/*", "text/html"] {
            let mut request = anon.request_builder(Method::GET, path);
            request.header(header::ACCEPT, accept);

            let response = anon.run::<()>(request).await;
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path} {accept}");
        }
    }
}
