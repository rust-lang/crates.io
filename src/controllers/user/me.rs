use crate::auth::AuthCheck;
use crate::controllers::helpers::pagination::PaginationOptions;
use crate::models::krate::CrateName;
use crate::models::{CrateOwner, OwnerKind, PublicUser, User, Version, VersionOwnerAction};
use crate::schema::{crate_owners, crates, emails, oauth_github, users, versions};
use crate::server::ServerContext;
use crate::util::errors::AppResult;
use crate::util::no_store;
use crate::views::{EncodableMe, EncodablePrivateUser, EncodableVersion, OwnedCrate};
use axum::Json;
use axum_extra::TypedHeader;
use axum_extra::headers::CacheControl;
use diesel::prelude::*;
use diesel::sql_types::{BigInt, Integer};
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use futures_util::FutureExt;
use http::request::Parts;
use serde::Serialize;

/// Get the currently authenticated user.
#[utoipa::path(
    get,
    path = "/api/v1/me",
    security(("cookie" = [])),
    tag = "users",
    extensions(("x-internal" = json!(true))),
    responses(
        (status = 200, description = "Successful Response", body = inline(EncodableMe)),
        (status = "4XX", description = "Client Error", body = crate::util::errors::ApiErrorResponse<'_>),
        (status = "5XX", description = "Server Error", body = crate::util::errors::ApiErrorResponse<'_>),
    ),
)]
pub async fn get_authenticated_user(
    ctx: ServerContext,
    req: Parts,
) -> AppResult<(TypedHeader<CacheControl>, Json<EncodableMe>)> {
    let mut conn = ctx.db_read_prefer_primary().await?;
    let user_id = AuthCheck::only_cookie()
        .check(&req, &mut conn)
        .await?
        .user_id();

    Ok((
        no_store(),
        Json(authenticated_user(&mut conn, user_id).await?.user),
    ))
}

/// Loads the profile of the user with the given id.
pub async fn authenticated_user(
    conn: &mut AsyncPgConnection,
    user_id: i32,
) -> AppResult<AuthenticatedUser> {
    let ((user, verified, email, verification_sent), owned_crates) = tokio::try_join!(
        users::table
            .find(user_id)
            .left_join(emails::table)
            .left_join(oauth_github::table)
            .select((
                User::as_select(),
                emails::verified.nullable(),
                emails::email.nullable(),
                emails::token_generated_at.nullable().is_not_null(),
            ))
            .first::<(User, Option<bool>, Option<String>, bool)>(&mut &*conn)
            .boxed(),
        CrateOwner::by_owner_kind(OwnerKind::User)
            .inner_join(crates::table)
            .filter(crate_owners::owner_id.eq(user_id))
            .select((crates::id, crates::name, crate_owners::email_notifications))
            .order(crates::name.asc())
            .load(&mut &*conn)
            .boxed()
    )?;

    crate::auth::ensure_not_locked(&user)?;

    let owned_crates = owned_crates
        .into_iter()
        .map(|(id, name, email_notifications)| OwnedCrate {
            id,
            name,
            email_notifications,
        })
        .collect();

    let verified = verified.unwrap_or(false);
    let verification_sent = verified || verification_sent;
    let session_epoch = user.session_epoch;
    Ok(AuthenticatedUser {
        user: EncodableMe {
            user: EncodablePrivateUser::from(user, email, verified, verification_sent),
            owned_crates,
        },
        session_epoch,
    })
}

#[derive(Debug)]
pub struct AuthenticatedUser {
    pub user: EncodableMe,
    pub session_epoch: i32,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct UpdatesResponse {
    /// The list of recent versions of crates that the authenticated user follows.
    pub versions: Vec<EncodableVersion>,

    #[schema(inline)]
    pub meta: UpdatesResponseMeta,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct UpdatesResponseMeta {
    /// Whether there are more versions to be loaded.
    pub more: bool,
}

/// List versions of crates that the authenticated user follows.
#[utoipa::path(
    get,
    path = "/api/v1/me/updates",
    security(("cookie" = [])),
    tag = "versions",
    extensions(("x-internal" = json!(true))),
    responses(
        (status = 200, description = "Successful Response", body = inline(UpdatesResponse)),
        (status = "4XX", description = "Client Error", body = crate::util::errors::ApiErrorResponse<'_>),
        (status = "5XX", description = "Server Error", body = crate::util::errors::ApiErrorResponse<'_>),
    ),
)]
pub async fn get_authenticated_user_updates(
    ctx: ServerContext,
    req: Parts,
) -> AppResult<(TypedHeader<CacheControl>, Json<UpdatesResponse>)> {
    let mut conn = ctx.db_read_prefer_primary().await?;
    let auth = AuthCheck::only_cookie().check(&req, &mut conn).await?;

    let pagination = PaginationOptions::builder().gather(&req)?;
    let version_ids = followed_version_ids(&mut conn, auth.user_id(), &pagination).await?;
    let more = version_ids.len() as i64 >= pagination.per_page;

    let data = versions::table
        .inner_join(crates::table)
        .left_outer_join(users::table.left_join(oauth_github::table))
        .filter(versions::id.eq_any(version_ids))
        .order(versions::created_at.desc())
        .select(<(Version, CrateName, Option<PublicUser>)>::as_select())
        .load(&mut conn)
        .await?;

    let versions = data.iter().map(|(v, ..)| v).collect::<Vec<_>>();
    let actions = VersionOwnerAction::for_versions(&conn, &versions).await?;
    let data = data
        .into_iter()
        .zip(actions)
        .map(|((v, cn, pb), voas)| (v, cn, pb, voas));

    let versions = data
        .into_iter()
        .map(|(version, crate_name, published_by, actions)| {
            EncodableVersion::from(version, &crate_name.name, published_by, actions)
        })
        .collect::<Vec<_>>();

    Ok((
        no_store(),
        Json(UpdatesResponse {
            versions,
            meta: UpdatesResponseMeta { more },
        }),
    ))
}

/// Loads the IDs of one page of versions of the crates that the user follows,
/// sorted from newest to oldest.
async fn followed_version_ids(
    conn: &mut AsyncPgConnection,
    user_id: i32,
    pagination: &PaginationOptions,
) -> QueryResult<Vec<i32>> {
    #[derive(QueryableByName)]
    struct Row {
        #[diesel(sql_type = Integer)]
        id: i32,
    }

    // The CTE makes PostgreSQL find the versions of the followed crates before
    // it sorts them. In a single query, the `LIMIT` can make it scan all versions
    // from newest to oldest instead, which is slow if the followed crates have
    // few recent versions.
    //
    // `MATERIALIZED` is required because PostgreSQL otherwise inlines the CTE,
    // which turns this back into a single query.
    let query = r#"
        WITH followed_versions AS MATERIALIZED (
            SELECT versions.id, versions.created_at
            FROM follows
            JOIN versions ON versions.crate_id = follows.crate_id
            WHERE follows.user_id = $1
        )
        SELECT id
        FROM followed_versions
        ORDER BY created_at DESC
        LIMIT $2 OFFSET $3
    "#;

    let rows: Vec<Row> = diesel::sql_query(query)
        .bind::<Integer, _>(user_id)
        .bind::<BigInt, _>(pagination.per_page)
        .bind::<BigInt, _>(pagination.offset().unwrap_or(0))
        .load(conn)
        .await?;

    Ok(rows.into_iter().map(|row| row.id).collect())
}
