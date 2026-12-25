use crate::fns::canon_crate_name;
use crate::models::version::TopVersions;
use crate::models::{CrateOwner, Owner, OwnerKind, PublicUser, User, Version};
use crate::schema::*;
use crate::utils::like::escape_like;
use diesel::associations::Identifiable;
use diesel::dsl;
use diesel::pg::Pg;
use diesel::prelude::*;
use diesel::sql_types::{Bool, Text};
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use jiff::Timestamp;
use secrecy::SecretString;
use serde::Serialize;

use super::Team;

#[derive(Debug, Clone, HasQuery)]
#[diesel(table_name = crates)]
pub struct CrateName {
    pub name: String,
}

#[derive(Debug, Clone, Identifiable, AsChangeset, HasQuery, Serialize)]
#[diesel(table_name = crates)]
pub struct Crate {
    pub id: i32,
    pub name: String,
    pub updated_at: Timestamp,
    pub created_at: Timestamp,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub documentation: Option<String>,
    pub repository: Option<String>,
    pub max_upload_size: Option<i32>,
    pub max_features: Option<i16>,
    pub trustpub_only: bool,
}

/// We literally never want to select `textsearchable_index_col`
/// so we provide this type and constant to pass to `.select`
type AllColumns = (
    crates::id,
    crates::name,
    crates::updated_at,
    crates::created_at,
    crates::description,
    crates::homepage,
    crates::documentation,
    crates::repository,
    crates::max_upload_size,
    crates::max_features,
    crates::trustpub_only,
);

pub const ALL_COLUMNS: AllColumns = (
    crates::id,
    crates::name,
    crates::updated_at,
    crates::created_at,
    crates::description,
    crates::homepage,
    crates::documentation,
    crates::repository,
    crates::max_upload_size,
    crates::max_features,
    crates::trustpub_only,
);

type All = diesel::dsl::Select<crates::table, diesel::dsl::AsSelect<Crate, diesel::pg::Pg>>;
type WithName<'a> = diesel::dsl::Eq<canon_crate_name<crates::name>, canon_crate_name<&'a str>>;

#[derive(Insertable, AsChangeset, Default, Debug)]
#[diesel(
    table_name = crates,
    check_for_backend(diesel::pg::Pg),
    treat_none_as_null = true,
)]
pub struct NewCrate<'a> {
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub homepage: Option<&'a str>,
    pub documentation: Option<&'a str>,
    pub readme: Option<&'a str>,
    pub repository: Option<&'a str>,
    pub max_upload_size: Option<i32>,
    pub max_features: Option<i16>,
}

impl NewCrate<'_> {
    /// Updates the metadata of the crate with the given ID.
    ///
    /// The name and the limits of the crate stay unchanged. Returns
    /// [`diesel::NotFound`] if the crate does not exist.
    pub async fn update(&self, crate_id: i32, mut conn: &AsyncPgConnection) -> QueryResult<Crate> {
        use diesel::update;

        update(crates::table.find(crate_id))
            .set((
                crates::description.eq(self.description),
                crates::homepage.eq(self.homepage),
                crates::documentation.eq(self.documentation),
                crates::readme.eq(self.readme),
                crates::repository.eq(self.repository),
            ))
            .returning(Crate::as_returning())
            .get_result(&mut conn)
            .await
    }

    pub async fn create(&self, conn: &mut AsyncPgConnection, user_id: i32) -> QueryResult<Crate> {
        conn.transaction(async |conn| {
            let krate: Crate = diesel::insert_into(crates::table)
                .values(self)
                .on_conflict_do_nothing()
                .returning(Crate::as_returning())
                .get_result(conn)
                .await?;

            CrateOwner::builder()
                .crate_id(krate.id)
                .user_id(user_id)
                .created_by(user_id)
                .build()
                .insert(conn)
                .await?;

            Ok(krate)
        })
        .await
    }
}

impl Crate {
    pub fn max_upload_size(&self) -> Option<u32> {
        self.max_upload_size
            .and_then(|size| u32::try_from(size).ok())
    }

    /// SQL filter based on whether the crate's name loosely matches the given
    /// string.
    ///
    /// The operator used varies based on the input.
    pub fn loosly_matches_name<QS>(
        name: &str,
    ) -> Box<dyn BoxableExpression<QS, Pg, SqlType = Bool> + '_>
    where
        crates::name: SelectableExpression<QS>,
    {
        if name.len() > 2 {
            // `-` is escaped too because `canon_crate_name()` turns it into `_`,
            // which is a wildcard in `LIKE` patterns.
            let escaped_name = escape_like(name).replace('-', r"\-");
            let pattern = format!("%{escaped_name}%");
            Box::new(canon_crate_name(crates::name).like(canon_crate_name(pattern)))
        } else {
            diesel::infix_operator!(MatchesWord, "%>");
            Box::new(MatchesWord::new(
                canon_crate_name(crates::name),
                name.into_sql::<Text>(),
            ))
        }
    }

    /// SQL filter with the = binary operator
    pub fn with_name(name: &str) -> WithName<'_> {
        canon_crate_name(crates::name).eq(canon_crate_name(name))
    }

    #[dsl::auto_type(no_type_alias)]
    pub fn by_name<'a>(name: &'a str) -> _ {
        let all: All = Crate::all();
        let filter: WithName<'a> = Self::with_name(name);
        all.filter(filter)
    }

    #[dsl::auto_type(no_type_alias)]
    pub fn by_exact_name<'a>(name: &'a str) -> _ {
        let all: All = Crate::all();
        all.filter(crates::name.eq(name))
    }

    pub fn all() -> All {
        crates::table.select(Self::as_select())
    }

    pub async fn find_version(
        &self,
        mut conn: &AsyncPgConnection,
        version: &str,
    ) -> QueryResult<Option<Version>> {
        Version::belonging_to(self)
            .filter(versions::num.eq(version))
            .select(Version::as_select())
            .first(&mut conn)
            .await
            .optional()
    }

    /// Return both the newest (most recently updated) and
    /// highest version (in semver order) for the current crate,
    /// where all top versions are not yanked.
    pub async fn top_versions(&self, mut conn: &AsyncPgConnection) -> QueryResult<TopVersions> {
        Ok(TopVersions::from_date_version_pairs(
            Version::belonging_to(self)
                .filter(versions::yanked.eq(false))
                .select((versions::created_at, versions::num))
                .load(&mut conn)
                .await?,
        ))
    }

    pub async fn owners(&self, conn: &AsyncPgConnection) -> QueryResult<Vec<Owner>> {
        let (users, teams) = tokio::try_join!(User::owning(self, conn), Team::owning(self, conn))?;

        let users = users.into_iter().map(Owner::User);
        let teams = teams.into_iter().map(Owner::Team);

        Ok(users.chain(teams).collect())
    }

    /// Soft-deletes the selected owner identities and returns the number of active rows removed.
    /// Missing or already deleted owners are ignored, and an empty selection removes nothing.
    pub async fn remove_owners(
        &self,
        mut conn: &AsyncPgConnection,
        owners: &[(OwnerKind, i32)],
    ) -> QueryResult<usize> {
        let user_ids = owners
            .iter()
            .filter_map(|&(kind, id)| (kind == OwnerKind::User).then_some(id));
        let team_ids = owners
            .iter()
            .filter_map(|&(kind, id)| (kind == OwnerKind::Team).then_some(id));
        let selected_users = crate_owners::owner_kind
            .eq(OwnerKind::User)
            .and(crate_owners::owner_id.eq_any(user_ids));
        let selected_teams = crate_owners::owner_kind
            .eq(OwnerKind::Team)
            .and(crate_owners::owner_id.eq_any(team_ids));

        diesel::update(crate_owners::table)
            .filter(crate_owners::crate_id.eq(self.id))
            .filter(crate_owners::deleted.eq(false))
            .filter(selected_users.or(selected_teams))
            .set(crate_owners::deleted.eq(true))
            .execute(&mut conn)
            .await
    }
}

/// Details of a newly created invite.
#[derive(Debug)]
pub enum NewOwnerInvite {
    /// The invitee was a [`PublicUser`], and they must accept the invite through the
    /// UI or via the provided invite token.
    User(PublicUser, SecretString),

    /// The invitee was a [`Team`], and they were immediately added as an owner.
    Team(Team),
}
