//! Endpoints that expose metadata about a crate
//!
//! These endpoints provide data that could be obtained directly from the
//! index or cached metadata which was extracted (client side) from the
//! `Cargo.toml` file.

use crate::controllers::krate::CratePath;
use crate::models::{
    Category, Crate, CrateCategory, CrateKeyword, Keyword, PublicUser, TopVersions, Version,
    VersionOwnerAction,
};
use crate::schema::*;
use crate::server::ServerContext;
use crate::util::errors::{
    AppResult, BoxedAppError, bad_request, crate_not_found, version_not_found,
};
use crate::views::{EncodableCategory, EncodableCrate, EncodableKeyword, EncodableVersion};
use axum::Json;
use axum::extract::{FromRequestParts, Query};
use diesel::prelude::*;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Deserialize, FromRequestParts, utoipa::IntoParams)]
#[from_request(via(Query))]
#[into_params(parameter_in = Query)]
pub struct FindQueryParams {
    /// Additional data to include in the response.
    ///
    /// Valid values: `versions`, `keywords`, `categories`, `badges`,
    /// `downloads`, `default_version`, or `full`.
    ///
    /// Defaults to `full` for backwards compatibility.
    ///
    /// **Note**: `versions` and `default_version` share the same key `versions`, therefore `default_version` will be ignored if both are provided.
    ///
    /// This parameter expects a comma-separated list of values.
    include: Option<String>,
}

/// Response returned when getting crate metadata.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CrateGetResponse {
    /// The crate metadata.
    #[serde(rename = "crate")]
    krate: EncodableCrate,

    /// The versions of the crate.
    #[schema(required = true, example = json!(null))]
    versions: Option<Vec<EncodableVersion>>,

    /// The keywords of the crate.
    #[schema(required = true, example = json!(null))]
    keywords: Option<Vec<EncodableKeyword>>,

    /// The categories of the crate.
    #[schema(required = true, example = json!(null))]
    categories: Option<Vec<EncodableCategory>>,
}

/// Gets crate metadata (for the `new` crate).
///
/// This endpoint works around a small limitation in `axum` and is delegating
/// to the `GET /api/v1/crates/{name}` endpoint internally.
#[utoipa::path(
    get,
    path = "/api/v1/crates/new",
    tag = "crates",
    responses(
        (status = 200, description = "Successful Response", body = inline(CrateGetResponse)),
        (status = "4XX", description = "Client Error", body = crate::util::errors::ApiErrorResponse<'_>),
        (status = "5XX", description = "Server Error", body = crate::util::errors::ApiErrorResponse<'_>),
    ),
)]
pub async fn find_new_crate(
    ctx: ServerContext,
    params: FindQueryParams,
) -> AppResult<Json<CrateGetResponse>> {
    let name = "new".to_string();
    find_crate(ctx, CratePath { name }, params).await
}

/// Gets crate metadata.
#[utoipa::path(
    get,
    path = "/api/v1/crates/{name}",
    params(CratePath, FindQueryParams),
    tag = "crates",
    responses(
        (status = 200, description = "Successful Response", body = inline(CrateGetResponse)),
        (status = "4XX", description = "Client Error", body = crate::util::errors::ApiErrorResponse<'_>),
        (status = "5XX", description = "Server Error", body = crate::util::errors::ApiErrorResponse<'_>),
    ),
)]
pub async fn find_crate(
    ctx: ServerContext,
    path: CratePath,
    params: FindQueryParams,
) -> AppResult<Json<CrateGetResponse>> {
    let mut conn = ctx.db_read().await?;

    let include = params
        .include
        .map(|mode| ShowIncludeMode::from_str(&mode))
        .transpose()?
        .unwrap_or_default();

    let (krate, downloads, default_version, yanked, num_versions): (
        Crate,
        i64,
        Option<String>,
        Option<bool>,
        Option<i32>,
    ) = Crate::by_name(&path.name)
        .inner_join(crate_downloads::table)
        .left_join(default_versions::table)
        .left_join(versions::table.on(default_versions::version_id.eq(versions::id)))
        .select((
            Crate::as_select(),
            crate_downloads::downloads,
            versions::num.nullable(),
            versions::yanked.nullable(),
            default_versions::num_versions.nullable(),
        ))
        .first(&mut conn)
        .await
        .optional()?
        .ok_or_else(|| crate_not_found(&path.name))?;

    // Since `versions` and `default_version` share the same key (versions), we should only settle
    // the `include.default_version` when `include.versions` is not included, and ignore when no
    // `default_version` available.
    let include_default_version =
        include.default_version && !include.versions && default_version.is_some();
    let (
        versions_and_publishers,
        default_versions_and_publishers,
        top_versions,
        kws,
        cats,
        recent_downloads,
    ) = tokio::try_join!(
        load_versions_and_publishers(&conn, &krate, include.versions),
        load_default_versions_and_publishers(
            &conn,
            &krate,
            default_version.as_deref(),
            include_default_version,
        ),
        // If all versions are loaded anyway, the top versions are derived from them below.
        load_top_versions(&conn, &krate, !include.versions),
        load_keywords(&conn, &krate, include.keywords),
        load_categories(&conn, &krate, include.categories),
        load_recent_downloads(&conn, krate.id, include.downloads),
    )?;

    let ids = versions_and_publishers
        .as_ref()
        .map(|vps| vps.iter().map(|v| v.0.id).collect());

    let versions_publishers_and_audit_actions = if let Some(versions_and_publishers) =
        versions_and_publishers.or(default_versions_and_publishers)
    {
        let versions = versions_and_publishers
            .iter()
            .map(|(v, _)| v)
            .collect::<Vec<_>>();
        let actions = VersionOwnerAction::for_versions(&conn, &versions).await?;
        Some(
            versions_and_publishers
                .into_iter()
                .zip(actions)
                .map(|((v, pb), aas)| (v, pb, aas))
                .collect::<Vec<_>>(),
        )
    } else {
        None
    };

    let top_versions = top_versions.or_else(|| {
        let pairs = versions_publishers_and_audit_actions
            .as_ref()?
            .iter()
            .filter(|(v, _, _)| !v.yanked)
            .cloned()
            .map(|(v, _, _)| (v.created_at, v.num));
        Some(TopVersions::from_date_version_pairs(pairs))
    });

    let encodable_crate = EncodableCrate::from(
        krate.clone(),
        default_version.as_deref(),
        num_versions.unwrap_or_default(),
        yanked,
        top_versions.as_ref(),
        ids,
        kws.as_deref(),
        cats.as_deref(),
        false,
        downloads,
        recent_downloads,
    );

    let encodable_versions = versions_publishers_and_audit_actions.map(|vpa| {
        vpa.into_iter()
            .map(|(v, pb, aas)| EncodableVersion::from(v, &krate.name, pb, aas))
            .collect::<Vec<_>>()
    });

    let encodable_keywords = kws.map(|kws| {
        kws.into_iter()
            .map(Keyword::into)
            .collect::<Vec<EncodableKeyword>>()
    });

    let encodable_cats = cats.map(|cats| {
        cats.into_iter()
            .map(Category::into)
            .collect::<Vec<EncodableCategory>>()
    });

    Ok(Json(CrateGetResponse {
        krate: encodable_crate,
        versions: encodable_versions,
        keywords: encodable_keywords,
        categories: encodable_cats,
    }))
}

type VersionsAndPublishers = (Version, Option<PublicUser>);

async fn load_versions_and_publishers(
    conn: &AsyncPgConnection,
    krate: &Crate,
    includes: bool,
) -> AppResult<Option<Vec<VersionsAndPublishers>>> {
    if !includes {
        return Ok(None);
    }

    _load_versions_and_publishers(conn, krate, None).await
}

async fn load_default_versions_and_publishers(
    conn: &AsyncPgConnection,
    krate: &Crate,
    version_num: Option<&str>,
    includes: bool,
) -> AppResult<Option<Vec<VersionsAndPublishers>>> {
    if !includes || version_num.is_none() {
        return Ok(None);
    }

    let records = _load_versions_and_publishers(conn, krate, version_num)
        .await?
        .ok_or_else(|| {
            version_not_found(
                &krate.name,
                version_num.expect("default_version should not be None"),
            )
        })?;
    Ok(Some(records))
}

/// Loads the top versions of a crate with a narrow query over its non-yanked versions.
async fn load_top_versions(
    conn: &AsyncPgConnection,
    krate: &Crate,
    includes: bool,
) -> AppResult<Option<TopVersions>> {
    if !includes {
        return Ok(None);
    }

    Ok(Some(krate.top_versions(conn).await?))
}

async fn load_keywords(
    mut conn: &AsyncPgConnection,
    krate: &Crate,
    includes: bool,
) -> AppResult<Option<Vec<Keyword>>> {
    if !includes {
        return Ok(None);
    }

    let kws = CrateKeyword::belonging_to(krate)
        .inner_join(keywords::table)
        .select(Keyword::as_select())
        .load(&mut conn)
        .await?;
    Ok(Some(kws))
}

async fn load_categories(
    mut conn: &AsyncPgConnection,
    krate: &Crate,
    includes: bool,
) -> AppResult<Option<Vec<Category>>> {
    if !includes {
        return Ok(None);
    }

    let cats = CrateCategory::belonging_to(krate)
        .inner_join(categories::table)
        .select(Category::as_select())
        .load(&mut conn)
        .await?;
    Ok(Some(cats))
}

async fn load_recent_downloads(
    mut conn: &AsyncPgConnection,
    crate_id: i32,
    includes: bool,
) -> AppResult<Option<i64>> {
    if !includes {
        return Ok(None);
    }

    let downloads = recent_crate_downloads::table
        .filter(recent_crate_downloads::crate_id.eq(crate_id))
        .select(recent_crate_downloads::downloads)
        .get_result(&mut conn)
        .await
        .optional()?;
    Ok(downloads)
}

async fn _load_versions_and_publishers(
    mut conn: &AsyncPgConnection,
    krate: &Crate,
    version_num: Option<&str>,
) -> AppResult<Option<Vec<VersionsAndPublishers>>> {
    let mut query = Version::belonging_to(krate)
        .left_outer_join(users::table.left_join(oauth_github::table))
        .select(<(Version, Option<PublicUser>)>::as_select())
        .order_by(versions::id.desc())
        .into_boxed();

    if let Some(num) = version_num {
        query = query.filter(versions::num.eq(num));
    }

    let results = query.load(&mut conn).await?;
    Ok(Some(results))
}

#[derive(Debug)]
struct ShowIncludeMode {
    versions: bool,
    keywords: bool,
    categories: bool,
    badges: bool,
    downloads: bool,
    default_version: bool,
}

impl Default for ShowIncludeMode {
    fn default() -> Self {
        // Send everything for legacy clients that expect the full response
        Self {
            versions: true,
            keywords: true,
            categories: true,
            badges: true,
            downloads: true,
            default_version: true,
        }
    }
}

impl ShowIncludeMode {
    const INVALID_COMPONENT: &'static str = "invalid component for ?include= (expected 'versions', 'keywords', 'categories', 'badges', 'downloads', 'default_version', or 'full')";
}

impl FromStr for ShowIncludeMode {
    type Err = BoxedAppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut mode = Self {
            versions: false,
            keywords: false,
            categories: false,
            badges: false,
            downloads: false,
            default_version: false,
        };
        for component in s.split(',') {
            match component {
                "" => {}
                "full" => {
                    mode = Self {
                        versions: true,
                        keywords: true,
                        categories: true,
                        badges: true,
                        downloads: true,
                        default_version: true,
                    }
                }
                "versions" => mode.versions = true,
                "keywords" => mode.keywords = true,
                "categories" => mode.categories = true,
                "badges" => mode.badges = true,
                "downloads" => mode.downloads = true,
                "default_version" => mode.default_version = true,
                _ => return Err(bad_request(Self::INVALID_COMPONENT)),
            }
        }
        Ok(mode)
    }
}
