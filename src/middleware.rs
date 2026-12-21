pub mod block_traffic;
pub mod cargo_compat;
pub mod cdn_auth;
mod common_headers;
pub mod context;
mod debug;
mod frontend_html;
pub mod log_request;
pub mod normalize_path;
pub mod real_ip;
mod require_user_agent;
mod static_or_continue;
mod svelte_redirect;
mod trace_request;
mod update_metrics;

use axum::Router;
use axum::middleware::{ResponseAxumBodyLayer, from_fn, from_fn_with_state};
use axum_extra::either::Either;
use axum_extra::middleware::option_layer;
use http::StatusCode;
use secrecy::SecretString;
use std::sync::Arc;
use std::time::Duration;
use tower::layer::util::Identity;
use tower_http::add_extension::AddExtensionLayer;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::compression::{CompressionLayer, CompressionLevel};
use tower_http::timeout::{RequestBodyTimeoutLayer, TimeoutLayer};
use tower_http::trace::TraceLayer;

use crate::Env;
use crate::server::ServerContext;

pub fn apply_axum_middleware(ctx: ServerContext, router: Router<()>) -> Router {
    let config = &ctx.config;
    let env = config.env;

    // The middleware stacks here have been split for compile performance
    // reasons. The type signatures of the `ServiceBuilder` were approaching
    // dozens of kilobytes, triggering exponential behaviors in the compiler.
    // Splitting the stacks into two smaller stacks seem to avoid this problem.
    //
    // See also https://github.com/rust-lang/crates.io/pull/7443.

    let middlewares_1 = tower::ServiceBuilder::new()
        .layer(from_fn(self::real_ip::middleware))
        .layer(from_fn(log_request::log_requests))
        .layer(CatchPanicLayer::new())
        .layer(from_fn_with_state(
            ctx.clone(),
            update_metrics::update_metrics,
        ))
        // Optionally print debug information for each request
        // To enable, set the environment variable: `RUST_LOG=crates_io::middleware=debug`
        .layer(conditional_layer(env == Env::Development, || {
            from_fn(debug::debug_requests)
        }));

    let cdn_auth_tokens = Arc::<[SecretString]>::from(config.cdn_auth_tokens.clone());
    let cdn_auth_layer = (!cdn_auth_tokens.is_empty())
        .then(|| from_fn_with_state(cdn_auth_tokens, cdn_auth::middleware));

    let middlewares_2 = tower::ServiceBuilder::new()
        .layer(option_layer(cdn_auth_layer))
        .layer(from_fn_with_state(
            ctx.config.cargo_compat_status_code_config,
            cargo_compat::middleware,
        ))
        .layer(from_fn_with_state(
            ctx.clone(),
            crates_io_session::attach_session,
        ))
        .layer(from_fn(require_user_agent::require_user_agent))
        .layer(from_fn_with_state(ctx.clone(), block_traffic::middleware))
        .layer(from_fn(common_headers::add_common_headers))
        .layer(conditional_layer(config.frontend.serve_html, || {
            from_fn(svelte_redirect::redirect)
        }))
        .layer(conditional_layer(env == Env::Development, || {
            from_fn(static_or_continue::serve_local_uploads)
        }))
        .layer(conditional_layer(config.frontend.serve_dist, || {
            from_fn(static_or_continue::serve_svelte)
        }))
        .layer(conditional_layer(config.frontend.serve_html, || {
            from_fn_with_state(ctx.clone(), frontend_html::serve)
        }))
        .layer(AddExtensionLayer::new(ctx.clone()));

    router
        .layer(middlewares_2)
        .layer(middlewares_1)
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(30),
        ))
        .layer(RequestBodyTimeoutLayer::new(Duration::from_secs(30)))
        .layer(CompressionLayer::new().quality(CompressionLevel::Fastest))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(trace_request::make_span)
                .on_response(trace_request::on_response)
                .on_failure(()),
        )
}

pub fn conditional_layer<L, F: FnOnce() -> L>(
    condition: bool,
    layer: F,
) -> Either<(ResponseAxumBodyLayer, L), Identity> {
    option_layer(condition.then(layer))
}
