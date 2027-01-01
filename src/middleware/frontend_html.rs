//! Serve the frontend HTML.
//!
//! Paths intended for the inner `api_handler` are passed along to the remaining middleware layers
//! as normal. Requests not intended for the backend will be served HTML to boot the SvelteKit
//! frontend.
//!
//! An earlier middleware layer serves the static files. Requests for missing files below `/_app/`
//! and `/assets/` end up here and receive a 404 response instead of the HTML.
//!
//! Pages below `/crates/` are looked up in the database. If the crate or version does not exist,
//! the HTML is served with a 404 status, so that browsers show the error page of the frontend.
//! Otherwise, the OpenGraph tags describe the crate or version.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use crates_io_database::models::Crate;
use crates_io_database::schema::{crates, versions};
use crates_io_validation::validate_crate_name;
use diesel::prelude::*;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use futures_util::FutureExt;
use futures_util::future::{BoxFuture, Shared};
use http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use minijinja::AutoEscape;
use percent_encoding::percent_decode_str;
use tracing::warn;

use crate::server::ServerContext;
use crate::storage::StorageKey;

const PATH_PREFIX_CRATES: &str = "/crates/";
/// Path prefixes that only contain static files, not frontend pages.
const PATH_PREFIXES_STATIC: [&str; 2] = ["/_app/", "/assets/"];
const TEMPLATE_NAME: &str = "index";

/// The [`Shared`] allows for multiple tasks to wait on a single future, [`BoxFuture`] allows
/// us to name the type in the declaration of static variables, and the [`Arc`] ensures
/// the [`minijinja::Environment`] doesn't get cloned each request.
type TemplateEnvFut = Shared<BoxFuture<'static, Arc<minijinja::Environment<'static>>>>;
type TemplateCache = moka::future::Cache<String, String>;

/// Initializes [`minijinja::Environment`] given the SvelteKit fallback
/// document at `path`. This should only be done once as it will load said
/// file from persistent storage.
async fn init_template_env(path: PathBuf) -> Arc<minijinja::Environment<'static>> {
    let template = tokio::fs::read_to_string(&path)
        .await
        .unwrap_or_else(|err| {
            let path = path.display();
            panic!("Error loading {path} template: {err}. Is the Svelte frontend built yet?")
        });

    Arc::new(create_template_env(template))
}

/// Creates a [`minijinja::Environment`] that contains the given template and
/// escapes all values that are inserted into it.
fn create_template_env(template: String) -> minijinja::Environment<'static> {
    let mut env = minijinja::Environment::empty();

    // The callback only affects templates that are added after this call.
    env.set_auto_escape_callback(|_| AutoEscape::Html);
    env.add_template_owned(TEMPLATE_NAME, template)
        .expect("Error loading template");

    env
}

/// Initializes the [`moka::future::Cache`] used to cache the rendered HTML.
fn init_html_cache(max_capacity: u64) -> TemplateCache {
    moka::future::CacheBuilder::new(max_capacity)
        .name("rendered_index_html")
        .build()
}

pub async fn serve(ctx: ServerContext, request: Request, next: Next) -> Response {
    let path = request.uri().path();
    // The "/git/" prefix is only used in development (when within a docker container)
    if path.starts_with("/api/") || path.starts_with("/git/") {
        next.run(request).await
    } else if PATH_PREFIXES_STATIC.iter().any(|p| path.starts_with(p)) {
        // Browsers can't use the HTML in place of a script or an image. Below
        // `/_app/immutable/`, they would also cache a successful response for years.
        StatusCode::NOT_FOUND.into_response()
    } else {
        if !matches!(*request.method(), Method::HEAD | Method::GET) {
            let headers =
                HeaderMap::from_iter([(header::ALLOW, HeaderValue::from_static("GET,HEAD"))]);
            return (StatusCode::METHOD_NOT_ALLOWED, headers).into_response();
        }

        let lookup = match CratePagePath::parse(path) {
            Some(path) => path.lookup(&ctx).await,
            None => CratePageLookup::Skipped,
        };

        let (status, render_result) = match lookup {
            CratePageLookup::Found(page) => (StatusCode::OK, render_crate_html(&ctx, &page).await),
            CratePageLookup::Missing => (StatusCode::NOT_FOUND, render_generic_html(&ctx).await),
            CratePageLookup::Skipped => (StatusCode::OK, render_generic_html(&ctx).await),
        };

        match render_result {
            Ok(html) => {
                // Serve the static page to bootstrap the frontend
                (status, axum::response::Html(html)).into_response()
            }
            Err(err) => {
                tracing::error!("Error rendering HTML: {:?}", err);
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
    }
}

/// The crate name and version in the path of a page below [`PATH_PREFIX_CRATES`].
#[derive(Debug)]
struct CratePagePath {
    name: String,
    /// The path segment after the crate name, if it is a valid semver version.
    version: Option<String>,
}

impl CratePagePath {
    /// Returns `None` if the path does not belong to the page of a crate.
    fn parse(path: &str) -> Option<Self> {
        let mut segments = path
            .strip_prefix(PATH_PREFIX_CRATES)?
            .split('/')
            .map(|segment| percent_decode_str(segment).decode_utf8_lossy());

        let name = segments.next().filter(|name| !name.is_empty())?;
        let version = segments
            .next()
            .filter(|version| semver::Version::parse(version).is_ok());

        Some(Self {
            name: name.into_owned(),
            version: version.map(|version| version.into_owned()),
        })
    }

    /// Looks up the crate and version in the database.
    ///
    /// Errors and timeouts are logged and treated like a skipped lookup, so that
    /// the frontend stays available without the database.
    async fn lookup(&self, ctx: &ServerContext) -> CratePageLookup {
        let Some(timeout) = ctx.config.frontend.crate_page_lookup_timeout else {
            return CratePageLookup::Skipped;
        };

        // Invalid names can't exist in the database, and PostgreSQL would reject
        // names that contain null bytes with an error.
        if validate_crate_name("crate", &self.name).is_err() {
            return CratePageLookup::Missing;
        }

        let result = tokio::time::timeout(timeout, async {
            let conn = ctx.db_read().await?;
            anyhow::Ok(self.load(&conn).await?)
        })
        .await;

        let name = &self.name;
        match result {
            Ok(Ok(Some(page))) => CratePageLookup::Found(page),
            Ok(Ok(None)) => CratePageLookup::Missing,
            Ok(Err(error)) => {
                warn!(crate.name = %name, "Failed to look up crate `{name}` for its page: {error:#}");
                CratePageLookup::Skipped
            }
            Err(_) => {
                warn!(crate.name = %name, "Timed out looking up crate `{name}` for its page");
                CratePageLookup::Skipped
            }
        }
    }

    /// Returns `None` if the crate or version does not exist.
    async fn load(&self, mut conn: &AsyncPgConnection) -> QueryResult<Option<CratePage>> {
        // Without a version, the join condition is never true.
        let version_join = versions::crate_id
            .eq(crates::id)
            .and(versions::num.nullable().eq(self.version.as_deref()));

        let row = crates::table
            .left_join(versions::table.on(version_join))
            .filter(Crate::with_name(&self.name))
            .select((
                crates::name,
                crates::description,
                (versions::num, versions::description).nullable(),
            ))
            .first::<(String, Option<String>, Option<(String, Option<String>)>)>(&mut conn)
            .await
            .optional()?;

        let Some((name, crate_description, version)) = row else {
            return Ok(None);
        };

        Ok(match (&self.version, version) {
            (None, _) => Some(CratePage {
                title: name.clone(),
                description: crate_description,
                name,
            }),
            (Some(_), Some((num, description))) => Some(CratePage {
                title: format!("{name} {num}"),
                description,
                name,
            }),
            (Some(_), None) => None,
        })
    }
}

/// The result of [`CratePagePath::lookup()`].
enum CratePageLookup {
    Found(CratePage),
    /// The crate or version does not exist.
    Missing,
    /// It is unknown whether the crate and version exist, or the page does not
    /// belong to a crate.
    Skipped,
}

/// The database content for the OpenGraph tags of a crate page.
struct CratePage {
    /// The name of the crate as it was published, which can differ from the
    /// name in the path.
    name: String,
    title: String,
    /// The description of the version on version pages, and the description of
    /// the crate on all other pages.
    description: Option<String>,
}

/// Returns the template environment, which is initialized by the first call.
async fn template_env(ctx: &ServerContext) -> Arc<minijinja::Environment<'static>> {
    static TEMPLATE_ENV: OnceLock<TemplateEnvFut> = OnceLock::new();

    // `OnceLock::get_or_init()` blocks as long as its initializer is running in another
    // thread. Note that this won't take long, as the constructed Futures are not awaited
    // during initialization.
    let template_env = TEMPLATE_ENV.get_or_init(|| {
        let path = ctx.config.frontend.html_template_path.clone();
        init_template_env(path).boxed().shared()
    });

    template_env.clone().await
}

/// Renders the HTML for the page of an existing crate.
///
/// Crate pages use their generated image. They get no video, because the video
/// animates the static fallback image of the other pages.
async fn render_crate_html(
    ctx: &ServerContext,
    page: &CratePage,
) -> Result<String, Arc<minijinja::Error>> {
    let tags = OgTags {
        title: Some(&page.title),
        description: page.description.as_deref(),
        image_url: &ctx.storage.location(&StorageKey::for_og_image(&page.name)),
        video_url: None,
    };

    let env = template_env(ctx).await;
    Ok(render_html(&env, &tags)?)
}

/// Renders the HTML without any content that is specific to the page, or
/// returns it from the cache.
async fn render_generic_html(ctx: &ServerContext) -> Result<String, Arc<minijinja::Error>> {
    static RENDERED_HTML_CACHE: OnceLock<TemplateCache> = OnceLock::new();

    let (og_image_url, og_video_url) = generic_og_urls(&ctx.config.domain_name);

    // Fetch the HTML from cache given `og_image_url` as key or render it
    let html_cache = RENDERED_HTML_CACHE
        .get_or_init(|| init_html_cache(ctx.config.frontend.html_render_cache_max_capacity));

    let entry = html_cache
        .entry_by_ref(&og_image_url)
        .or_try_insert_with::<_, minijinja::Error>(async {
            let env = template_env(ctx).await;
            let tags = OgTags {
                title: None,
                description: None,
                image_url: &og_image_url,
                video_url: Some(&og_video_url),
            };
            render_html(&env, &tags)
        })
        .await?;

    Ok(entry.into_value())
}

/// Returns the OpenGraph image and video URLs for pages without their own image.
///
/// The static assets are loaded from `domain_name`, so that each deployment
/// references the files that it serves itself.
fn generic_og_urls(domain_name: &str) -> (String, String) {
    let assets_url = format!("https://{domain_name}/assets");
    let image_url = format!("{assets_url}/og-image.png");
    let video_url = format!("{assets_url}/og-video.mp4");
    (image_url, video_url)
}

/// The OpenGraph tags that depend on the page.
struct OgTags<'a> {
    /// The template contains a generic title for pages without their own.
    title: Option<&'a str>,
    /// The template contains a generic description for pages without their own.
    description: Option<&'a str>,
    image_url: &'a str,
    video_url: Option<&'a str>,
}

/// Renders the frontend HTML with the given OpenGraph tags.
fn render_html(
    env: &minijinja::Environment<'_>,
    tags: &OgTags<'_>,
) -> Result<String, minijinja::Error> {
    // The URLs only contain configured values and valid crate names. Escaping them
    // would replace their slashes, which some link preview clients may not decode.
    let safe_url = |url: &str| minijinja::Value::from_safe_string(url.into());

    env.get_template(TEMPLATE_NAME)?
        .render(minijinja::context! {
            og_title => tags.title,
            og_description => tags.description,
            og_image_url => safe_url(tags.image_url),
            og_video_url => tags.video_url.map(safe_url),
        })
}

#[cfg(test)]
mod tests {
    use claims::{assert_none, assert_some};

    use super::{CratePagePath, OgTags, create_template_env, generic_og_urls, render_html};

    const TAGS: OgTags<'_> = OgTags {
        title: None,
        description: None,
        image_url: "https://static.crates.io/og-images/foo.png",
        video_url: None,
    };

    /// Renders `svelte/src/app.html` and returns its OpenGraph lines.
    fn render_og_tags(tags: &OgTags<'_>) -> String {
        let env = create_template_env(include_str!("../../svelte/src/app.html").into());

        let html = render_html(&env, tags).unwrap();
        html.lines()
            .filter(|line| line.contains("og:"))
            .map(str::trim)
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn test_render_html_without_og_video() {
        insta::assert_snapshot!(render_og_tags(&TAGS));
    }

    #[test]
    fn test_render_html_with_og_video() {
        insta::assert_snapshot!(render_og_tags(&OgTags {
            video_url: Some("https://crates.io/assets/og-video.mp4"),
            ..TAGS
        }));
    }

    #[test]
    fn test_generic_og_urls() {
        let (image_url, video_url) = generic_og_urls("staging.crates.io");
        assert_eq!(image_url, "https://staging.crates.io/assets/og-image.png");
        assert_eq!(video_url, "https://staging.crates.io/assets/og-video.mp4");
    }

    #[test]
    fn test_parse_crate_page_path() {
        const CRATE_PATHS: &[(&str, &str, Option<&str>)] = &[
            ("/crates/tokio", "tokio", None),
            ("/crates/tokio/", "tokio", None),
            ("/crates/tokio/versions", "tokio", None),
            ("/crates/tokio/versions/1.0.0", "tokio", None),
            ("/crates/tokio/1.0", "tokio", None),
            ("/crates/tokio/1.0.0", "tokio", Some("1.0.0")),
            ("/crates/tokio/1.0.0/code", "tokio", Some("1.0.0")),
            ("/crates/tokio/1.0.0+a", "tokio", Some("1.0.0+a")),
            ("/crates/tokio/1.0.0%2Ba", "tokio", Some("1.0.0+a")),
            ("/crates/foo%2Dbar", "foo-bar", None),
        ];

        for (path, name, version) in CRATE_PATHS.iter().copied() {
            let parsed = assert_some!(CratePagePath::parse(path), "{path}");
            assert_eq!(parsed.name, name, "{path}");
            assert_eq!(parsed.version.as_deref(), version, "{path}");
        }

        for path in [
            "/",
            "/crates",
            "/crates/",
            "/dashboard/",
            "/settings/profile",
        ] {
            assert_none!(CratePagePath::parse(path), "{path}");
        }
    }
}
