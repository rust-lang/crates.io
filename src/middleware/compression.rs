//! Response compression.

use tower_http::compression::predicate::{And, DefaultPredicate, NotForContentType, Predicate};
use tower_http::compression::{CompressionLayer, CompressionLevel};

/// Compresses responses with the fastest compression level.
///
/// Videos are already compressed, and compressing them would also drop their
/// `Accept-Ranges` header, which video players rely on.
pub fn layer() -> CompressionLayer<And<DefaultPredicate, NotForContentType>> {
    let predicate = DefaultPredicate::new().and(NotForContentType::const_new("video/"));

    CompressionLayer::new()
        .quality(CompressionLevel::Fastest)
        .compress_when(predicate)
}

#[cfg(test)]
mod tests {
    use super::layer as compression_layer;
    use axum::body::{Body, HttpBody};
    use axum::response::IntoResponse;
    use claims::{assert_none, assert_some_eq};
    use http::header::{ACCEPT_ENCODING, ACCEPT_RANGES, CONTENT_ENCODING, CONTENT_TYPE};
    use http::{Request, Response};
    use std::convert::Infallible;
    use tower::{Layer, ServiceExt, service_fn};

    async fn response_for(content_type: &'static str) -> Response<impl HttpBody> {
        let handler = move |_: Request<Body>| async move {
            // Like `ServeDir`, advertise range support on full responses.
            let headers = [(CONTENT_TYPE, content_type), (ACCEPT_RANGES, "bytes")];
            Ok::<_, Infallible>((headers, "a".repeat(1024)).into_response())
        };
        let service = compression_layer().layer(service_fn(handler));

        let request = Request::get("/")
            .header(ACCEPT_ENCODING, "gzip")
            .body(Body::empty())
            .unwrap();

        service.oneshot(request).await.unwrap()
    }

    #[tokio::test]
    async fn compresses_text() {
        let response = response_for("text/html").await;
        let headers = response.headers();
        assert_some_eq!(headers.get(CONTENT_ENCODING), "gzip");
    }

    #[tokio::test]
    async fn skips_video() {
        let response = response_for("video/mp4").await;
        let headers = response.headers();
        assert_none!(headers.get(CONTENT_ENCODING));
        assert_some_eq!(headers.get(ACCEPT_RANGES), "bytes");
    }
}
