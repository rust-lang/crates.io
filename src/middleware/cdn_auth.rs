use crate::middleware::log_request::RequestLogExt;
use crate::util::errors::forbidden;
use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use http::HeaderName;
use secrecy::{ExposeSecret, SecretString};
use std::sync::Arc;

pub const X_CRATES_ORIGIN_AUTH: HeaderName = HeaderName::from_static("x-crates-origin-auth");

/// Rejects requests that did not pass through one of our CDNs.
///
/// Fastly and CloudFront send the [`X_CRATES_ORIGIN_AUTH`] header with a
/// secret token. Requests sent directly to the Heroku app do not have it. The
/// middleware accepts a request when the header matches one of the tokens from
/// the `CRATES_ORIGIN_AUTH_TOKEN` environment variable, and rejects all other
/// requests with `403 Forbidden`.
pub async fn middleware(
    State(tokens): State<Arc<[SecretString]>>,
    req: Request,
    next: Next,
) -> Response {
    let cause = match req.headers().get(X_CRATES_ORIGIN_AUTH) {
        None => "missing CDN auth header",
        Some(value) if tokens.iter().any(|token| value == token.expose_secret()) => {
            return next.run(req).await;
        }
        Some(_) => "invalid CDN auth header",
    };

    req.request_log().add("cause", cause);
    forbidden("Direct access to the origin server is not allowed").into_response()
}
