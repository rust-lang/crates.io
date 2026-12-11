//! Endpoint for searching and discovery functionality

use crate::auth::AuthCheck;
use axum::Json;
use axum::extract::FromRequestParts;
use axum_extra::TypedHeader;
use axum_extra::extract::Query;
use axum_extra::headers::CacheControl;
use derive_more::Deref;
use diesel::alias;
use diesel::dsl::{InnerJoinQuerySource, LeftJoinQuerySource, exists};
use diesel::prelude::*;
use diesel::sql_types::Bool;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use diesel_full_text_search::{configuration::TsConfigurationByName, *};
use http::request::Parts;
use serde::{Deserialize, Serialize};
use tracing::{Instrument, info_span};
use utoipa::IntoParams;

use crate::controllers::helpers::Paginate;
use crate::models::{Crate, CrateOwner, OwnerKind, TopVersions};
use crate::schema::*;
use crate::server::ServerContext;
use crate::util::errors::{AppResult, bad_request};
use crate::views::EncodableCrate;

use crate::controllers::helpers::pagination::{Page, PaginationOptions, PaginationQueryParams};
use crate::models::krate::ALL_COLUMNS;
use crate::util::RequestUtils;
use crate::util::no_store;
use crate::util::string_excl_null::StringExclNull;
use crates_io_database::fns::{array_agg, canon_crate_name, lower};
use crates_io_database::utils::like::escape_like;

/// The maximum number of crates that are ranked by relevance for a search
/// query (see [`FilterParams::relevance_candidate_ids`]).
const RELEVANCE_CANDIDATE_LIMIT: i64 = 1000;

/// Response returned when listing crates.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CrateListResponse {
    crates: Vec<EncodableCrate>,

    #[schema(inline)]
    meta: CrateListMeta,
}

/// Pagination metadata for a crate list response.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CrateListMeta {
    /// The total number of crates that match the query.
    #[schema(example = 123)]
    total: i64,

    /// Query string to the next page of results, if any.
    #[schema(required = true, example = "?page=3")]
    next_page: Option<String>,

    /// Query string to the previous page of results, if any.
    #[schema(required = true, example = "?page=1")]
    prev_page: Option<String>,
}

/// Returns a list of crates.
///
/// Called in a variety of scenarios in the front end, including:
/// - Alphabetical listing of crates
/// - List of crates under a specific owner
/// - Listing a user's followed crates
///
/// When sorting by relevance, only the first 1000 results can be accessed, even
/// though `meta.total` may report a higher number of matching crates.
#[utoipa::path(
    get,
    path = "/api/v1/crates",
    params(CrateListQueryParams, PaginationQueryParams),
    security(
        (),
        ("api_token" = []),
        ("cookie" = []),
    ),
    tag = "crates",
    responses(
        (status = 200, description = "Successful Response", body = inline(CrateListResponse)),
        (status = "4XX", description = "Client Error", body = crate::util::errors::ApiErrorResponse<'_>),
        (status = "5XX", description = "Server Error", body = crate::util::errors::ApiErrorResponse<'_>),
    ),
)]
pub async fn list_crates(
    ctx: ServerContext,
    params: CrateListQueryParams,
    req: Parts,
) -> AppResult<(Option<TypedHeader<CacheControl>>, Json<CrateListResponse>)> {
    // Notes:
    // The different use cases this function covers is handled through passing
    // in parameters in the GET request.
    //
    // We would like to stop adding functionality in here. It was built like
    // this to keep the number of database queries low, though given Rust's
    // low performance overhead, this is a soft goal to have, and can afford
    // more database transactions if it aids understandability.
    //
    // All of the edge cases for this function are not currently covered
    // in testing, and if they fail, it is difficult to determine what
    // caused the break. In the future, we should look at splitting this
    // function out to cover the different use cases, and create unit tests
    // for them.

    let mut conn = ctx.db_read().await?;

    use diesel::sql_types::Float;
    use seek::*;

    let filter_params = FilterParams::from(params, &req, &mut conn).await?;

    // When the results are filtered by the followed crates of the authenticated
    // user, the response depends on the user's identity and must not be cached.
    let cache_control = filter_params.auth_user_id.map(|_| no_store());

    let sort = filter_params.sort.as_deref();

    let selection = (
        ALL_COLUMNS,
        false.into_sql::<Bool>(),
        crate_downloads::downloads,
        recent_crate_downloads::downloads.nullable(),
        0_f32.into_sql::<Float>(),
        versions::num.nullable(),
        versions::yanked.nullable(),
        default_versions::num_versions.nullable(),
    );

    let mut seek: Option<Seek> = None;
    let mut query = filter_params
        .make_query()
        .inner_join(crate_downloads::table)
        .left_join(recent_crate_downloads::table)
        .left_join(default_versions::table)
        .left_join(versions::table.on(default_versions::version_id.eq(versions::id)))
        .select(selection);

    if let Some(q_string) = &filter_params.q_string
        && !q_string.is_empty()
    {
        let q_string = q_string.as_str();

        let sort = sort.unwrap_or("relevance");

        query = query.order(Crate::with_name(q_string).desc());

        if sort == "relevance" {
            // Ranking every crate that matches the query is prohibitively
            // expensive for short or common terms (see
            // `relevance_candidate_ids`), so we restrict the ranking to a
            // bounded set of the most promising candidates. Results beyond this
            // set are intentionally not reachable when sorting by relevance.
            let candidate_ids = filter_params
                .relevance_candidate_ids(&mut conn, RELEVANCE_CANDIDATE_LIMIT)
                .await?;
            query = query.filter(crates::id.eq_any(candidate_ids));

            let q = plainto_tsquery_with_search_config(TsConfigurationByName("english"), q_string);
            let rank = ts_rank_cd(crates::textsearchable_index_col, q);
            query = query.select((
                ALL_COLUMNS,
                Crate::with_name(q_string),
                crate_downloads::downloads,
                recent_crate_downloads::downloads.nullable(),
                rank,
                versions::num.nullable(),
                versions::yanked.nullable(),
                default_versions::num_versions.nullable(),
            ));
            seek = Some(Seek::Relevance);
            // Within equal relevance, prefer the more popular crate. Common
            // terms produce many ties on `ts_rank_cd`, so without this the top
            // results would be ordered alphabetically by name.
            query = query
                .then_order_by(rank.desc())
                .then_order_by(recent_crate_downloads::downloads.desc().nulls_last())
        } else {
            query = query.select((
                ALL_COLUMNS,
                Crate::with_name(q_string),
                crate_downloads::downloads,
                recent_crate_downloads::downloads.nullable(),
                0_f32.into_sql::<Float>(),
                versions::num.nullable(),
                versions::yanked.nullable(),
                default_versions::num_versions.nullable(),
            ));
            seek = Some(Seek::Query);
        }
    }

    // Any sort other than 'relevance' (default) would ignore exact crate name matches
    // Seek-based pagination requires a unique ordering to avoid unexpected row skipping
    // during pagination.
    // Therefore, when the ordering isn't unique an auxiliary ordering column should be added
    // to ensure predictable pagination behavior.
    if sort == Some("downloads") {
        seek = Some(Seek::Downloads);
        query = query.order((crate_downloads::downloads.desc(), crates::id.desc()))
    } else if sort == Some("recent-downloads") {
        seek = Some(Seek::RecentDownloads);
        query = query.order((
            recent_crate_downloads::downloads.desc().nulls_last(),
            crates::id.desc(),
        ))
    } else if sort == Some("recent-updates") {
        seek = Some(Seek::RecentUpdates);
        query = query.order((crates::updated_at.desc(), crates::id.desc()));
    } else if sort == Some("new") {
        seek = Some(Seek::New);
        query = query.order((crates::created_at.desc(), crates::id.desc()));
    } else {
        seek = seek.or(Some(Seek::Name));
        // Since the name is unique value, the inherent ordering becomes naturally unique.
        // Therefore, an additional auxiliary ordering column is unnecessary in this case.
        query = query.then_order_by(crates::name.asc())
    }

    let pagination: PaginationOptions = PaginationOptions::builder()
        .limit_page_numbers()
        .enable_seek(true)
        .gather(&req)?;

    let explicit_page = matches!(pagination.page, Page::Numeric(_));

    // When sorting by relevance only the first `RELEVANCE_CANDIDATE_LIMIT`
    // results are reachable, so reject explicit pages that start beyond it
    // instead of returning an empty page. Seek pagination needs no equivalent:
    // it stops handing out keys once it reaches the boundary.
    if matches!(seek, Some(Seek::Relevance))
        && let Some(offset) = pagination.offset()
        && offset >= RELEVANCE_CANDIDATE_LIMIT
    {
        return Err(bad_request(format!(
            "Cannot page beyond the first {RELEVANCE_CANDIDATE_LIMIT} results when sorting by relevance. Please take a look at https://crates.io/data-access for alternatives."
        )));
    }

    // To avoid breaking existing users, seek-based pagination is only used if an explicit page has
    // not been provided. This way clients relying on meta.next_page will use the faster seek-based
    // paginations, while client hardcoding pages handling will use the slower offset-based code.
    let (total, next_page, prev_page, data) = if !explicit_page && let Some(seek) = seek {
        if let Some(condition) = seek
            .after(&pagination.page)?
            .map(|s| filter_params.seek_after(&s))
        {
            query = query.filter(condition);
        }

        // This does a full index-only scan over the crates table to gather how many crates were
        // published. Unfortunately on PostgreSQL counting the rows in a table requires scanning
        // the table, and the `total` field is part of the stable registries API.
        //
        // If this becomes a problem in the future the crates count could be denormalized, at least
        // for the filterless happy path.
        let count_query = filter_params.make_query().count();
        let query = query.pages_pagination_with_count_query(pagination, count_query);
        let span = info_span!("db.query", message = "SELECT ..., COUNT(*) FROM crates");
        let data = query.load::<Record>(&mut conn).instrument(span).await?;
        (
            data.total(),
            data.next_seek_params(|last| seek.to_payload(last))?
                .map(|p| req.query_with_params(p)),
            None,
            data.into_iter().collect::<Vec<_>>(),
        )
    } else {
        let count_query = filter_params.make_query().count();
        let query = query.pages_pagination_with_count_query(pagination, count_query);
        let span = info_span!("db.query", message = "SELECT ..., COUNT(*) FROM crates");
        let data = query.load::<Record>(&mut conn).instrument(span).await?;
        (
            data.total(),
            data.next_page_params().map(|p| req.query_with_params(p)),
            data.prev_page_params().map(|p| req.query_with_params(p)),
            data.into_iter().collect::<Vec<_>>(),
        )
    };

    let crates = data.iter().map(|r| &r.krate).collect::<Vec<_>>();

    let span = info_span!("db.query", message = "SELECT ... FROM versions");
    let versions = PartialVersion::query()
        .filter(versions::crate_id.eq_any(crates.iter().map(|krate| krate.id)))
        .filter(versions::yanked.eq(false))
        .load(&mut conn)
        .instrument(span)
        .await?;
    let versions = versions.grouped_by(&crates).into_iter().map(|versions| {
        TopVersions::from_date_version_pairs(versions.into_iter().map(|v| (v.created_at, v.num)))
    });

    let crates = versions
        .zip(data)
        .map(|(max_version, record)| {
            EncodableCrate::from_minimal(
                record.krate,
                record.default_version.as_deref(),
                record.num_versions.unwrap_or_default(),
                record.yanked,
                Some(&max_version),
                record.exact_match,
                record.downloads,
                Some(record.recent_downloads.unwrap_or(0)),
            )
        })
        .collect::<Vec<_>>();

    Ok((
        cache_control,
        Json(CrateListResponse {
            crates,
            meta: CrateListMeta {
                total,
                next_page,
                prev_page,
            },
        }),
    ))
}

/// Query parameters for listing and filtering crates.
#[derive(Debug, Deserialize, FromRequestParts, IntoParams)]
#[from_request(via(Query))]
#[into_params(parameter_in = Query)]
pub struct CrateListQueryParams {
    /// The sort order of the crates.
    ///
    /// Valid values: `alphabetical`, `relevance`, `downloads`,
    /// `recent-downloads`, `recent-updates`, `new`.
    ///
    /// Defaults to `relevance` if `q` is set, otherwise `alphabetical`.
    sort: Option<String>,

    /// A search query string.
    #[serde(rename = "q")]
    #[param(inline)]
    q_string: Option<StringExclNull>,

    /// Set to `yes` to include yanked crates.
    #[param(example = "yes")]
    include_yanked: Option<String>,

    /// If set, only return crates that belong to this category, or one
    /// of its subcategories.
    #[param(inline)]
    category: Option<StringExclNull>,

    /// If set, only return crates matching all the given keywords.
    ///
    /// This parameter expects a space-separated list of keywords.
    #[param(inline)]
    all_keywords: Option<StringExclNull>,

    /// If set, only return crates matching the given keyword
    /// (ignored if `all_keywords` is set).
    #[param(inline)]
    keyword: Option<StringExclNull>,

    /// If set, only return crates with names that start with the given letter
    /// (ignored if `all_keywords` or `keyword` are set).
    #[param(inline)]
    letter: Option<StringExclNull>,

    /// If set, only crates owned by the given crates.io user ID are returned
    /// (ignored if `all_keywords`, `keyword`, or `letter` are set).
    user_id: Option<i32>,

    /// If set, only crates owned by the given crates.io team ID are returned.
    /// If more than one `team_id` is specified, will return crates owned by any
    /// of the given team IDs.
    /// (ignored if `all_keywords`, `keyword`, `letter`, or `user_id` are set).
    #[serde(default)]
    team_id: Vec<i32>,

    /// If set, only crates owned by users the current user follows are returned
    /// (ignored if `all_keywords`, `keyword`, `letter`, `user_id`,
    /// or `team_id` are set).
    ///
    /// The exact value of this parameter is ignored, but it must not be empty.
    #[param(example = "yes")]
    following: Option<String>,

    /// If set, only crates with the specified names are returned (ignored
    /// if `all_keywords`, `keyword`, `letter`, `user_id`, `team_id`,
    /// or `following` are set).
    #[serde(rename = "ids[]", default)]
    #[param(inline)]
    ids: Vec<StringExclNull>,
}

impl CrateListQueryParams {
    pub fn include_yanked(&self) -> bool {
        let include_yanked = self.include_yanked.as_ref();
        include_yanked.map(|s| s == "yes").unwrap_or(true)
    }
}

#[derive(Deref)]
struct FilterParams {
    #[deref]
    search_params: CrateListQueryParams,
    letter: Option<char>,
    auth_user_id: Option<i32>,
}

impl FilterParams {
    async fn from(
        search_params: CrateListQueryParams,
        parts: &Parts,
        conn: &mut AsyncPgConnection,
    ) -> AppResult<Self> {
        const LETTER_ERROR: &str = "letter value must contain 1 character";
        let letter = match &search_params.letter {
            Some(s) => Some(s.chars().next().ok_or_else(|| bad_request(LETTER_ERROR))?),
            None => None,
        };

        let auth_user_id = match search_params.following {
            Some(_) => Some(AuthCheck::default().check(parts, conn).await?.user_id()),
            None => None,
        };

        Ok(Self {
            search_params,
            letter,
            auth_user_id,
        })
    }
}

impl FilterParams {
    fn make_query(&self) -> crates::BoxedQuery<'_, diesel::pg::Pg> {
        let mut query = crates::table.into_boxed();

        if let Some(q_string) = &self.q_string
            && !q_string.is_empty()
        {
            let q = plainto_tsquery_with_search_config(
                TsConfigurationByName("english"),
                q_string.as_str(),
            );
            query = query.filter(
                q.matches(crates::textsearchable_index_col)
                    .or(Crate::loosly_matches_name(q_string.as_str())),
            );
        }

        if let Some(cat) = &self.category {
            let subcategory_pattern = format!("{}::%", escape_like(cat));
            query = query.filter(
                crates::id.eq_any(
                    crates_categories::table
                        .select(crates_categories::crate_id)
                        .inner_join(categories::table)
                        .filter(
                            categories::slug
                                .eq(cat.as_str())
                                .or(categories::slug.like(subcategory_pattern)),
                        ),
                ),
            );
        }

        if let Some(kws) = &self.all_keywords {
            let names: Vec<_> = kws
                .split_whitespace()
                .map(|name| name.to_lowercase())
                .collect();

            query = query.filter(
                crates_keywords::table
                    .inner_join(keywords::table)
                    .filter(crates_keywords::crate_id.eq(crates::id))
                    .select(array_agg(keywords::keyword))
                    .single_value()
                    .contains(names),
            );
        } else if let Some(kw) = &self.keyword {
            query = query.filter(
                crates::id.eq_any(
                    crates_keywords::table
                        .select(crates_keywords::crate_id)
                        .inner_join(keywords::table)
                        .filter(lower(keywords::keyword).eq(lower(kw.as_str()))),
                ),
            );
        } else if let Some(letter) = self.letter {
            let letter = letter.to_lowercase().to_string();
            let pattern = format!("{}%", escape_like(&letter));
            query = query.filter(canon_crate_name(crates::name).like(pattern));
        } else if let Some(user_id) = self.user_id {
            query = query.filter(
                crates::id.eq_any(
                    CrateOwner::by_owner_kind(OwnerKind::User)
                        .select(crate_owners::crate_id)
                        .filter(crate_owners::owner_id.eq(user_id)),
                ),
            );
        } else if !self.team_id.is_empty() {
            query = query.filter(
                crates::id.eq_any(
                    CrateOwner::by_owner_kind(OwnerKind::Team)
                        .select(crate_owners::crate_id)
                        .filter(crate_owners::owner_id.eq_any(&self.team_id)),
                ),
            );
        } else if let Some(user_id) = self.auth_user_id {
            query = query.filter(
                crates::id.eq_any(
                    follows::table
                        .select(follows::crate_id)
                        .filter(follows::user_id.eq(user_id)),
                ),
            );
        } else if !self.ids.is_empty() {
            query = query.filter(crates::name.eq_any(self.ids.iter().map(|s| s.as_str())));
        }

        if !self.include_yanked() {
            query = query.filter(exists(
                versions::table
                    .filter(versions::crate_id.eq(crates::id))
                    .filter(versions::yanked.eq(false)),
            ));
        }

        query
    }

    /// Returns the ids of the crates to rank by relevance for the search query.
    ///
    /// Ranking every match with `ts_rank_cd` is too expensive for short or
    /// common terms, which match a large fraction of crates each with a large,
    /// TOAST-ed `tsvector`. Instead we rank only the `limit` matches with the
    /// most recent downloads, plus any exact name match regardless of its
    /// download count.
    async fn relevance_candidate_ids(
        &self,
        conn: &mut AsyncPgConnection,
        limit: i64,
    ) -> AppResult<Vec<i32>> {
        let q_string = self.q_string.as_ref().expect("q_string should not be None");
        let ids = self
            .make_query()
            .left_join(recent_crate_downloads::table)
            .select(crates::id)
            .order((
                Crate::with_name(q_string.as_str()).desc(),
                recent_crate_downloads::downloads.desc().nulls_last(),
                crates::id,
            ))
            .limit(limit)
            .load::<i32>(conn)
            .await?;

        Ok(ids)
    }

    fn seek_after(&self, seek_payload: &seek::SeekPayload) -> BoxedCondition<'_> {
        use seek::*;

        let crates_aliased = alias!(crates as crates_aliased);
        let crate_name_by_id = |id: i32| {
            crates_aliased
                .find(id)
                .select(crates_aliased.field(crates::name))
                .single_value()
        };
        let conditions: Vec<BoxedCondition<'_>> = match *seek_payload {
            SeekPayload::Name(Name { id }) => {
                // Equivalent of:
                // ```
                // WHERE name > name'
                // ORDER BY name ASC
                // ```
                vec![Box::new(crates::name.nullable().gt(crate_name_by_id(id)))]
            }
            SeekPayload::New(New { created_at, id }) => {
                // Equivalent of:
                // ```
                // WHERE (created_at = created_at' AND id < id') OR created_at < created_at'
                // ORDER BY created_at DESC, id DESC
                // ```
                vec![
                    Box::new(
                        crates::created_at
                            .eq(created_at)
                            .and(crates::id.lt(id))
                            .nullable(),
                    ),
                    Box::new(crates::created_at.lt(created_at).nullable()),
                ]
            }
            SeekPayload::RecentUpdates(RecentUpdates { updated_at, id }) => {
                // Equivalent of:
                // ```
                // WHERE (updated_at = updated_at' AND id < id') OR updated_at < updated_at'
                // ORDER BY updated_at DESC, id DESC
                // ```
                vec![
                    Box::new(
                        crates::updated_at
                            .eq(updated_at)
                            .and(crates::id.lt(id))
                            .nullable(),
                    ),
                    Box::new(crates::updated_at.lt(updated_at).nullable()),
                ]
            }
            SeekPayload::RecentDownloads(RecentDownloads {
                recent_downloads,
                id,
            }) => {
                // Equivalent of:
                // for recent_downloads is not None:
                // ```
                // WHERE (recent_downloads = recent_downloads' AND id < id')
                //      OR (recent_downloads < recent_downloads' OR recent_downloads IS NULL)
                // ORDER BY recent_downloads DESC NULLS LAST, id DESC
                // ```
                // for recent_downloads is None:
                // ```
                // WHERE (recent_downloads IS NULL AND id < id')
                // ORDER BY recent_downloads DESC NULLS LAST, id DESC
                // ```
                match recent_downloads {
                    Some(dl) => {
                        vec![
                            Box::new(
                                recent_crate_downloads::downloads
                                    .eq(dl)
                                    .and(crates::id.lt(id))
                                    .nullable(),
                            ),
                            Box::new(
                                recent_crate_downloads::downloads
                                    .lt(dl)
                                    .or(recent_crate_downloads::downloads.is_null())
                                    .nullable(),
                            ),
                        ]
                    }
                    None => {
                        vec![Box::new(
                            recent_crate_downloads::downloads
                                .is_null()
                                .and(crates::id.lt(id))
                                .nullable(),
                        )]
                    }
                }
            }
            SeekPayload::Downloads(Downloads { downloads, id }) => {
                // Equivalent of:
                // ```
                // WHERE (downloads = downloads' AND id < id') OR downloads < downloads'
                // ORDER BY downloads DESC, id DESC
                // ```
                vec![
                    Box::new(
                        crate_downloads::downloads
                            .eq(downloads)
                            .and(crates::id.lt(id))
                            .nullable(),
                    ),
                    Box::new(crate_downloads::downloads.lt(downloads).nullable()),
                ]
            }
            SeekPayload::Query(Query { exact_match, id }) => {
                // Equivalent of:
                // ```
                // WHERE (exact_match = exact_match' AND name > name') OR exact_match < exact_match'
                // ORDER BY exact_match DESC, NAME ASC
                // ```
                let q_string = self.q_string.as_ref().expect("q_string should not be None");
                let name_exact_match = Crate::with_name(q_string);
                vec![
                    Box::new(
                        name_exact_match
                            .eq(exact_match)
                            .and(crates::name.nullable().gt(crate_name_by_id(id)))
                            .nullable(),
                    ),
                    Box::new(name_exact_match.lt(exact_match).nullable()),
                ]
            }
            SeekPayload::Relevance(Relevance {
                exact_match: exact,
                rank: rank_in,
                recent_downloads,
                id,
            }) => {
                // Equivalent of:
                // for recent_downloads is not None:
                // ```
                // WHERE (exact_match = exact_match' AND rank = rank' AND recent_downloads = recent_downloads' AND name > name')
                //      OR (exact_match = exact_match' AND rank = rank' AND (recent_downloads < recent_downloads' OR recent_downloads IS NULL))
                //      OR (exact_match = exact_match' AND rank < rank')
                //      OR exact_match < exact_match'
                // ORDER BY exact_match DESC, rank DESC, recent_downloads DESC NULLS LAST, name ASC
                // ```
                // for recent_downloads is None:
                // ```
                // WHERE (exact_match = exact_match' AND rank = rank' AND recent_downloads IS NULL AND name > name')
                //      OR (exact_match = exact_match' AND rank < rank')
                //      OR exact_match < exact_match'
                // ORDER BY exact_match DESC, rank DESC, recent_downloads DESC NULLS LAST, name ASC
                // ```
                let q_string = self.q_string.as_ref().expect("q_string should not be None");
                let q = plainto_tsquery_with_search_config(
                    TsConfigurationByName("english"),
                    q_string.as_str(),
                );
                let rank = ts_rank_cd(crates::textsearchable_index_col, q);
                let name_exact_match = Crate::with_name(q_string.as_str());
                let downloads = recent_crate_downloads::downloads;

                let mut conditions: Vec<BoxedCondition<'_>> = vec![
                    Box::new(name_exact_match.lt(exact).nullable()),
                    Box::new(name_exact_match.eq(exact).and(rank.lt(rank_in)).nullable()),
                ];
                // Break the exact-match/rank tie by recent downloads
                // (DESC NULLS LAST), then by name.
                match recent_downloads {
                    Some(dl) => {
                        conditions.push(Box::new(
                            name_exact_match
                                .eq(exact)
                                .and(rank.eq(rank_in))
                                .and(downloads.lt(dl).or(downloads.is_null()))
                                .nullable(),
                        ));
                        conditions.push(Box::new(
                            name_exact_match
                                .eq(exact)
                                .and(rank.eq(rank_in))
                                .and(downloads.eq(dl))
                                .and(crates::name.nullable().gt(crate_name_by_id(id)))
                                .nullable(),
                        ));
                    }
                    None => {
                        conditions.push(Box::new(
                            name_exact_match
                                .eq(exact)
                                .and(rank.eq(rank_in))
                                .and(downloads.is_null())
                                .and(crates::name.nullable().gt(crate_name_by_id(id)))
                                .nullable(),
                        ));
                    }
                }
                conditions
            }
        };

        conditions
            .into_iter()
            .fold(
                None,
                |merged_condition: Option<BoxedCondition<'_>>, condition| {
                    Some(match merged_condition {
                        Some(merged) => Box::new(merged.or(condition)),
                        None => condition,
                    })
                },
            )
            .expect("should be a reduced BoxedCondition")
    }
}

mod seek {
    use super::Record;
    use crate::controllers::helpers::pagination::seek;
    use chrono::Utc;
    use chrono::serde::ts_microseconds;

    seek!(
        pub enum Seek {
            Name {
                id: i32,
            },
            New {
                #[serde(with = "ts_microseconds")]
                created_at: chrono::DateTime<Utc>,
                id: i32,
            },
            RecentUpdates {
                #[serde(with = "ts_microseconds")]
                updated_at: chrono::DateTime<Utc>,
                id: i32,
            },
            RecentDownloads {
                recent_downloads: Option<i64>,
                id: i32,
            },
            Downloads {
                downloads: i64,
                id: i32,
            },
            Query {
                exact_match: bool,
                id: i32,
            },
            Relevance {
                exact_match: bool,
                rank: f32,
                recent_downloads: Option<i64>,
                id: i32,
            },
        }
    );

    impl Seek {
        pub(crate) fn to_payload(&self, record: &Record) -> SeekPayload {
            let id = record.krate.id;
            let updated_at = record.krate.updated_at;
            let created_at = record.krate.created_at;
            let exact_match = record.exact_match;
            let downloads = record.downloads;
            let recent_downloads = record.recent_downloads;
            let rank = record.rank;

            match *self {
                Seek::Name => SeekPayload::Name(Name { id }),
                Seek::New => SeekPayload::New(New { created_at, id }),
                Seek::RecentUpdates => SeekPayload::RecentUpdates(RecentUpdates { updated_at, id }),
                Seek::RecentDownloads => SeekPayload::RecentDownloads(RecentDownloads {
                    recent_downloads,
                    id,
                }),
                Seek::Downloads => SeekPayload::Downloads(Downloads { downloads, id }),
                Seek::Query => SeekPayload::Query(Query { exact_match, id }),
                Seek::Relevance => SeekPayload::Relevance(Relevance {
                    exact_match,
                    rank,
                    recent_downloads,
                    id,
                }),
            }
        }
    }
}

/// Version fields needed to calculate the listing's version summaries.
#[derive(Debug, Associations, HasQuery)]
#[diesel(table_name = versions, belongs_to(Crate))]
pub struct PartialVersion {
    pub crate_id: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub num: String,
}

#[derive(Debug, Clone, Queryable)]
struct Record {
    krate: Crate,
    exact_match: bool,
    downloads: i64,
    recent_downloads: Option<i64>,
    rank: f32,
    default_version: Option<String>,
    yanked: Option<bool>,
    num_versions: Option<i32>,
}

type QuerySource = LeftJoinQuerySource<
    LeftJoinQuerySource<
        LeftJoinQuerySource<
            InnerJoinQuerySource<crates::table, crate_downloads::table>,
            recent_crate_downloads::table,
        >,
        default_versions::table,
    >,
    versions::table,
    diesel::dsl::Eq<default_versions::version_id, versions::id>,
>;

type BoxedCondition<'a> = Box<
    dyn BoxableExpression<QuerySource, diesel::pg::Pg, SqlType = diesel::sql_types::Nullable<Bool>>
        + 'a,
>;
