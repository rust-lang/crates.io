//! Serve the frontend HTML.
//!
//! Paths intended for the inner `api_handler` are passed along to the remaining middleware layers
//! as normal. Requests not intended for the backend will be served HTML to boot the SvelteKit
//! frontend.
//!
//! An earlier middleware layer serves the static files. Requests for missing files below `/_app/`
//! and `/assets/` end up here and receive a 404 response instead of the HTML.
//!
//! For now, there is an additional check to see if the `Accept` header contains "html". This is
//! likely to be removed in the future.

use std::ops::Not;
use std::sync::{Arc, LazyLock, OnceLock};

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use futures_util::FutureExt;
use futures_util::future::{BoxFuture, Shared};
use http::{HeaderMap, HeaderValue, Method, StatusCode, header};

use crate::server::ServerContext;
use crate::storage::{Storage, StorageKey};

const PATH_PREFIX_CRATES: &str = "/crates/";
/// Path prefixes that only contain static files, not frontend pages.
const PATH_PREFIXES_STATIC: [&str; 2] = ["/_app/", "/assets/"];
const TEMPLATE_NAME: &str = "index";
const TEMPLATE_PATH: &str = "svelte/build/200.html";

/// The [`Shared`] allows for multiple tasks to wait on a single future, [`BoxFuture`] allows
/// us to name the type in the declaration of static variables, and the [`Arc`] ensures
/// the [`minijinja::Environment`] doesn't get cloned each request.
type TemplateEnvFut = Shared<BoxFuture<'static, Arc<minijinja::Environment<'static>>>>;
type TemplateCache = moka::future::Cache<String, String>;

/// Initializes [`minijinja::Environment`] given the SvelteKit fallback
/// document at [`TEMPLATE_PATH`]. This should only be done once as it will
/// load said file from persistent storage.
async fn init_template_env() -> Arc<minijinja::Environment<'static>> {
    let mut env = minijinja::Environment::empty();

    let template = tokio::fs::read_to_string(TEMPLATE_PATH)
        .await
        .unwrap_or_else(|err| {
            panic!(
                "Error loading {TEMPLATE_PATH} template: {err}. Is the Svelte frontend built yet?"
            )
        });

    env.add_template_owned(TEMPLATE_NAME, template)
        .expect("Error loading template");

    Arc::new(env)
}

/// Initializes the [`moka::future::Cache`] used to cache the rendered HTML.
fn init_html_cache(max_capacity: u64) -> TemplateCache {
    moka::future::CacheBuilder::new(max_capacity)
        .name("rendered_index_html")
        .build()
}

pub async fn serve(ctx: ServerContext, request: Request, next: Next) -> Response {
    static TEMPLATE_ENV: LazyLock<TemplateEnvFut> =
        LazyLock::new(|| init_template_env().boxed().shared());
    static RENDERED_HTML_CACHE: OnceLock<TemplateCache> = OnceLock::new();

    let path = &request.uri().path();
    // The "/git/" prefix is only used in development (when within a docker container)
    if path.starts_with("/api/") || path.starts_with("/git/") {
        next.run(request).await
    } else if PATH_PREFIXES_STATIC.iter().any(|p| path.starts_with(p)) {
        // Browsers can't use the HTML in place of a script or an image. Below
        // `/_app/immutable/`, they would also cache a successful response for years.
        StatusCode::NOT_FOUND.into_response()
    } else if request
        .headers()
        .get_all(header::ACCEPT)
        .iter()
        .any(|val| val.to_str().unwrap_or_default().contains("html"))
    {
        if !matches!(*request.method(), Method::HEAD | Method::GET) {
            let headers =
                HeaderMap::from_iter([(header::ALLOW, HeaderValue::from_static("GET,HEAD"))]);
            return (StatusCode::METHOD_NOT_ALLOWED, headers).into_response();
        }

        let (og_image_url, og_video_url) = og_urls(&ctx.storage, &ctx.config.domain_name, path);

        // Fetch the HTML from cache given `og_image_url` as key or render it
        let html_cache = RENDERED_HTML_CACHE
            .get_or_init(|| init_html_cache(ctx.config.frontend.html_render_cache_max_capacity));

        let render_result = html_cache
            .entry_by_ref(&og_image_url)
            .or_try_insert_with::<_, minijinja::Error>(async {
                // `LazyLock::deref` blocks as long as its initializer is running in another thread.
                // Note that this won't take long, as the constructed Futures are not awaited
                // during initialization.
                let template_env = &*TEMPLATE_ENV;

                let env = template_env.clone().await;
                render_html(&env, &og_image_url, og_video_url.as_deref())
            })
            .await;

        match render_result {
            Ok(entry) => {
                // Serve the static page to bootstrap the frontend
                axum::response::Html(entry.into_value()).into_response()
            }
            Err(err) => {
                tracing::error!("Error rendering HTML: {:?}", err);
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
    } else {
        // Return a 404 to crawlers that don't send `Accept: text/hml`.
        // This is to preserve legacy behavior and will likely change.
        // Most of these crawlers probably won't execute our frontend JS anyway, but
        // it would be nice to bootstrap the app for crawlers that do execute JS.
        StatusCode::NOT_FOUND.into_response()
    }
}

/// Returns the OpenGraph image and video URLs for the page at `path`.
///
/// Crate pages use their generated image. They get no video, because the video
/// animates the static fallback image of the other pages.
///
/// The static assets are loaded from `domain_name`, so that each deployment
/// references the files that it serves itself.
fn og_urls(storage: &Storage, domain_name: &str, path: &str) -> (String, Option<String>) {
    match extract_crate_name(path) {
        Some(name) => {
            let image_url = storage.location(&StorageKey::for_og_image(name));
            (image_url, None)
        }
        None => {
            let assets_url = format!("https://{domain_name}/assets");
            let image_url = format!("{assets_url}/og-image.png");
            let video_url = format!("{assets_url}/og-video.mp4");
            (image_url, Some(video_url))
        }
    }
}

/// Renders the frontend HTML with the given OpenGraph image and video URLs.
fn render_html(
    env: &minijinja::Environment<'_>,
    og_image_url: &str,
    og_video_url: Option<&str>,
) -> Result<String, minijinja::Error> {
    env.get_template(TEMPLATE_NAME)?
        .render(minijinja::context! { og_image_url, og_video_url })
}

/// Extracts the crate name from the path by stripping the
/// [`PATH_PREFIX_CRATES`] prefix and returning the first path segment from the
/// result. Returns `None` if the path was not prefixed with [`PATH_PREFIX_CRATES`].
fn extract_crate_name(path: &str) -> Option<&str> {
    let suffix = path.strip_prefix(PATH_PREFIX_CRATES)?;
    let len = suffix.find('/').unwrap_or(suffix.len());
    let krate = &suffix[..len];
    krate.is_empty().not().then_some(krate)
}

#[cfg(test)]
mod tests {
    use claims::{assert_none, assert_some_eq};
    use googletest::{assert_that, prelude::eq};

    use super::{TEMPLATE_NAME, extract_crate_name, og_urls, render_html};
    use crate::storage::{Storage, StorageConfig};

    const OG_IMAGE_URL: &str = "https://static.crates.io/og-images/foo.png";
    const OG_VIDEO_URL: &str = "https://crates.io/assets/og-video.mp4";

    /// Renders `svelte/src/app.html` and returns its OpenGraph lines.
    fn render_og_tags(og_video_url: Option<&str>) -> String {
        let mut env = minijinja::Environment::empty();
        env.add_template(TEMPLATE_NAME, include_str!("../../svelte/src/app.html"))
            .unwrap();

        let html = render_html(&env, OG_IMAGE_URL, og_video_url).unwrap();
        html.lines()
            .filter(|line| line.contains("og:"))
            .map(str::trim)
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn test_render_html_without_og_video() {
        insta::assert_snapshot!(render_og_tags(None));
    }

    #[test]
    fn test_render_html_with_og_video() {
        insta::assert_snapshot!(render_og_tags(Some(OG_VIDEO_URL)));
    }

    #[test]
    fn test_og_urls_for_crate_page() {
        let storage = Storage::from_config(&StorageConfig::in_memory());

        let (image_url, video_url) = og_urls(&storage, "staging.crates.io", "/crates/foo");
        assert_eq!(image_url, "/og-images/foo.png");
        assert_none!(video_url);
    }

    #[test]
    fn test_og_urls_for_other_page() {
        let storage = Storage::from_config(&StorageConfig::in_memory());

        let (image_url, video_url) = og_urls(&storage, "staging.crates.io", "/");
        assert_eq!(image_url, "https://staging.crates.io/assets/og-image.png");
        assert_some_eq!(video_url, "https://staging.crates.io/assets/og-video.mp4");
    }

    #[test]
    fn test_extract_crate_name() {
        const PATHS: &[(&str, Option<&str>)] = &[
            ("/crates/tokio", Some("tokio")),
            ("/crates/tokio/versions", Some("tokio")),
            ("/crates/tokio/", Some("tokio")),
            ("/", None),
            ("/crates", None),
            ("/crates/", None),
            ("/dashboard/", None),
            ("/settings/profile", None),
        ];

        for (path, expected) in PATHS.iter().copied() {
            assert_that!(extract_crate_name(path), eq(expected));
        }
    }
}
