//! Functionality for downloading crates and maintaining download counts
//!
//! Crate level functionality is located in `krate::downloads`.

use super::CrateVersionPath;
use crate::models::VersionDownload;
use crate::models::download::DOWNLOAD_HISTORY_DAYS;
use crate::schema::*;
use crate::server::ServerContext;
use crate::storage::StorageKey;
use crate::util::errors::{AppResult, bad_request};
use crate::util::{RequestUtils, redirect};
use crate::views::EncodableVersionDownload;
use axum::Json;
use axum::extract::{FromRequestParts, Query};
use axum::response::{IntoResponse, Response};
use axum_extra::json;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use http::request::Parts;
use http::{HeaderValue, header};
use jiff::civil::Date;
use jiff::tz::Offset;
use jiff::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct UrlResponse {
    /// The URL to the crate file.
    #[schema(example = "https://static.crates.io/crates/serde/serde-1.0.0.crate")]
    pub url: String,
}

/// Download a crate version.
///
/// This returns a URL to the location where the crate is stored.
#[utoipa::path(
    get,
    path = "/api/v1/crates/{name}/{version}/download",
    params(CrateVersionPath),
    tag = "versions",
    responses(
        (status = 302, description = "Successful Response (default)", headers(("location" = String, description = "The URL to the crate file."))),
        (status = 200, description = "Successful Response (for `content-type: application/json`)", body = inline(UrlResponse)),
        (status = "4XX", description = "Client Error", body = crate::util::errors::ApiErrorResponse<'_>),
        (status = "5XX", description = "Server Error", body = crate::util::errors::ApiErrorResponse<'_>),
    ),
)]
pub async fn download_version(
    ctx: ServerContext,
    path: CrateVersionPath,
    req: Parts,
) -> AppResult<Response> {
    let wants_json = req.wants_json();
    let key = StorageKey::for_crate_file(&path.name, &path.version);
    let redirect_url = ctx.storage.location(&key);
    let response = if wants_json {
        json!({ "url": redirect_url }).into_response()
    } else {
        redirect(redirect_url)
    };

    // The response body depends on the `Accept` request header.
    Ok((
        [(header::VARY, HeaderValue::from_static("accept"))],
        response,
    )
        .into_response())
}

#[derive(Debug, Deserialize, FromRequestParts, utoipa::IntoParams)]
#[from_request(via(Query))]
#[into_params(parameter_in = Query)]
pub struct DownloadsQueryParams {
    /// Only return download counts before this date.
    #[param(example = "2024-06-28")]
    before_date: Option<Date>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct DownloadsResponse {
    pub version_downloads: Vec<EncodableVersionDownload>,
}

/// Get the download counts for a crate version.
///
/// This includes the per-day downloads for the last 90 days.
#[utoipa::path(
    get,
    path = "/api/v1/crates/{name}/{version}/downloads",
    params(CrateVersionPath, DownloadsQueryParams),
    tag = "versions",
    responses(
        (status = 200, description = "Successful Response", body = inline(DownloadsResponse)),
        (status = "4XX", description = "Client Error", body = crate::util::errors::ApiErrorResponse<'_>),
        (status = "5XX", description = "Server Error", body = crate::util::errors::ApiErrorResponse<'_>),
    ),
)]
pub async fn get_version_downloads(
    ctx: ServerContext,
    path: CrateVersionPath,
    params: DownloadsQueryParams,
) -> AppResult<Json<DownloadsResponse>> {
    let mut conn = ctx.db_read().await?;
    let version = path.load_version(&conn).await?;

    let cutoff_end_date = params
        .before_date
        .unwrap_or_else(|| Offset::UTC.to_datetime(Timestamp::now()).date());

    let cutoff_start_date = cutoff_end_date
        .checked_sub((DOWNLOAD_HISTORY_DAYS - 1).days())
        .map_err(|_| bad_request("before_date is too early"))?;

    let version_downloads = VersionDownload::belonging_to(&version)
        .filter(version_downloads::date.between(cutoff_start_date, cutoff_end_date))
        .select(VersionDownload::as_select())
        .order(version_downloads::date)
        .load(&mut conn)
        .await?
        .into_iter()
        .map(VersionDownload::into)
        .collect();

    Ok(Json(DownloadsResponse { version_downloads }))
}
