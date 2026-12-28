use super::dialoguer;
use super::sync_index::canon;
use anyhow::{Context, ensure};
use colored::Colorize;
use crates_io::controllers::krate::delete::max_downloads;
use crates_io::db;
use crates_io::models::{NewDeletedCrate, users_by_username};
use crates_io::schema::{crate_downloads, crates, deleted_crates, users};
use crates_io::worker::jobs;
use crates_io_database::fns::canon_crate_name;
use crates_io_database::schema::dependencies;
use crates_io_worker::BackgroundJob;
use diesel::dsl::{count_star, sql};
use diesel::expression::SqlLiteral;
use diesel::prelude::*;
use diesel::sql_types::{Array, Text};
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use jiff::{SignedDuration, Timestamp};
use std::fmt::Display;

#[derive(clap::Parser, Debug)]
#[command(
    name = "delete-crate",
    about = "Purge all references to a crate from the database.",
    after_help = "Please be super sure you want to do this before running this!"
)]
pub struct Opts {
    /// Names of the crates
    #[arg(value_name = "NAME", required = true)]
    crate_names: Vec<String>,

    /// Don't ask for confirmation: yes, we are sure. Best for scripting.
    #[arg(short, long)]
    yes: bool,

    /// Your crates.io username.
    #[arg(long)]
    deleted_by: String,

    /// An optional message explaining why the crate was deleted.
    #[arg(long)]
    message: Option<String>,

    /// The amount of time (in hours) before making the crate available
    /// for re-registration.
    #[arg(long, default_value = "24")]
    availability_delay: i64,
}

pub async fn run(opts: Opts) -> anyhow::Result<()> {
    let mut conn = db::oneoff_connection()
        .await
        .context("Failed to establish database connection")?;

    delete_crates(&mut conn, opts).await
}

/// Deletes the crates selected by `opts` from the database and enqueues the
/// background jobs that remove them from the indexes and the storage.
///
/// Asks for confirmation first, unless [`Opts::yes`] is set.
///
/// If a name only matches an existing crate with a different spelling, the
/// command skips the name, because the background jobs could remove the index
/// entry of that crate. For names without any matching crate, it still enqueues
/// the jobs to clean up leftover index entries and files.
///
/// If a deletion fails, the command skips the background jobs for that crate,
/// because they would remove the files of a crate that still exists. It then
/// continues with the other crates.
///
/// Returns an error if a crate or user lookup, the confirmation prompt or any
/// of the deletions fails. A failed job insertion is only logged as a warning.
async fn delete_crates(conn: &mut AsyncPgConnection, opts: Opts) -> anyhow::Result<()> {
    let mut crate_names = opts.crate_names;
    crate_names.sort();

    let canon_names = crate_names.iter().map(|name| canon(name));
    let existing_crates = CrateInfo::query()
        .filter(canon_crate_name(crates::name).eq_any(canon_names))
        .load(conn)
        .await
        .context("Failed to look up crate name from the database")?;

    let find_crate = |name: &str| {
        let canon_name = canon(name);
        existing_crates
            .iter()
            .find(|info| canon(&info.name) == canon_name)
    };

    let deleted_by_id: i32 = users_by_username(&opts.deleted_by)
        .select(users::id)
        .first(conn)
        .await
        .context("Failed to look up `--deleted-by` user from the database")?;

    println!("Deleting the following crates:");
    println!();
    for name in &crate_names {
        match find_crate(name) {
            Some(info) if info.name == *name => println!(" - {} ({info})", name.bold()),
            Some(info) => println!(" - {name} (⚠️ skipped, the crate is named `{}`)", info.name),
            None => println!(" - {name} (⚠️ crate not found)"),
        }
    }
    println!();

    if !opts.yes && !dialoguer::confirm("Do you want to permanently delete these crates?").await? {
        return Ok(());
    }

    let now = Timestamp::now();
    let available_at = now + SignedDuration::from_hours(opts.availability_delay);

    let mut failed_names = Vec::new();

    for name in &crate_names {
        let existing_crate = find_crate(name);
        if let Some(crate_info) = existing_crate.filter(|info| info.name == *name) {
            let id = crate_info.id;

            let deleted_crate = NewDeletedCrate::builder(name)
                .created_at(&crate_info.created_at)
                .deleted_at(&now)
                .deleted_by(deleted_by_id)
                .maybe_message(opts.message.as_deref())
                .available_at(&available_at)
                .build();

            info!("{name}: Deleting crate from the database…");
            let result = conn
                .transaction(async |conn| delete_from_database(conn, id, deleted_crate).await)
                .await;

            if let Err(error) = result {
                warn!(%id, "{name}: Failed to delete crate from the database: {error}");
                failed_names.push(name.as_str());
                continue;
            };
        } else if let Some(crate_info) = existing_crate {
            warn!("{name}: Skipped, the crate is named `{}`", crate_info.name);
            continue;
        } else {
            info!("{name}: Skipped missing crate");
        };

        info!("{name}: Enqueuing background jobs…");
        let git_index_job = jobs::SyncToGitIndex::new(name);
        let sparse_index_job = jobs::SyncToSparseIndex::new(name);
        let delete_from_storage_job = jobs::DeleteCrateFromStorage::new(name.into());

        if let Err(error) = tokio::try_join!(
            git_index_job.enqueue(conn),
            sparse_index_job.enqueue(conn),
            delete_from_storage_job.enqueue(conn),
        ) {
            warn!("{name}: Failed to enqueue background job: {error}");
        }
    }

    let failed_names = failed_names.join(", ");
    ensure!(
        failed_names.is_empty(),
        "Failed to delete crates from the database: {failed_names}"
    );

    Ok(())
}

async fn delete_from_database(
    conn: &mut AsyncPgConnection,
    crate_id: i32,
    deleted_crate: NewDeletedCrate<'_>,
) -> anyhow::Result<()> {
    diesel::delete(crates::table.find(crate_id))
        .execute(conn)
        .await?;

    diesel::insert_into(deleted_crates::table)
        .values(deleted_crate)
        .execute(conn)
        .await?;

    Ok(())
}

#[derive(Debug, Clone, HasQuery)]
#[diesel(
    base_query = crates::table
        .inner_join(crate_downloads::table)
)]
struct CrateInfo {
    #[diesel(select_expression = crates::columns::name)]
    name: String,
    #[diesel(select_expression = crates::columns::id)]
    id: i32,
    #[diesel(select_expression = crates::columns::created_at)]
    created_at: Timestamp,
    #[diesel(select_expression = crate_downloads::columns::downloads)]
    downloads: i64,
    #[diesel(select_expression = owners_subquery())]
    owners: Vec<String>,
    #[diesel(select_expression = rev_deps_subquery())]
    rev_deps: i64,
}

impl Display for CrateInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let id = self.id;
        let owners = self.owners.join(", ");

        write!(f, "id={id}, owners={owners}")?;

        let mut downloads = format!("downloads={}", self.downloads);
        let age = Timestamp::now().duration_since(self.created_at);
        if self.downloads as u64 > max_downloads(&age) {
            downloads.push_str("🚨🚨🚨");
        }
        write!(f, ", {downloads}")?;

        if self.rev_deps > 0 {
            let rev_deps = format!("rev_deps={}", self.rev_deps).bright_red().bold();
            write!(f, ", {rev_deps}")?;
        }

        Ok(())
    }
}

/// A subquery that returns the owners of a crate as an array of strings.
#[diesel::dsl::auto_type]
fn owners_subquery() -> SqlLiteral<Array<Text>> {
    sql(r#"
        ARRAY(
            SELECT
                CASE WHEN crate_owners.owner_kind = 1 THEN
                    teams.login
                ELSE
                    users.username
                END
            FROM crate_owners
            LEFT JOIN teams ON teams.id = crate_owners.owner_id
            LEFT JOIN users ON users.id = crate_owners.owner_id
            WHERE crate_owners.crate_id = crates.id
            AND crate_owners.deleted = 'f'
        )
    "#)
}

/// A subquery that returns the number of reverse dependencies of a crate.
///
/// **Warning:** this is an incorrect reverse dependencies query, since it
/// includes the `dependencies` rows for all versions, not just the
/// "default version" per crate. However, it's good enough for our
/// purposes here.
#[diesel::dsl::auto_type]
fn rev_deps_subquery() -> _ {
    dependencies::table
        .select(count_star())
        .filter(dependencies::crate_id.eq(crates::id))
        .single_value()
        .assume_not_null()
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use crates_io_test_db::TestDatabase;
    use crates_io_test_utils::builders::{CrateBuilder, UserBuilder};
    use crates_io_worker::schema::background_jobs;
    use insta::assert_snapshot;
    use serde_json::Value;

    /// Creates the crates and the `admin` user, who owns them and runs the command.
    async fn create_crates(conn: &mut AsyncPgConnection, names: &[&str]) {
        let user_id = assert_ok!(UserBuilder::new("admin").insert(conn).await);
        for name in names {
            CrateBuilder::new(name, user_id).expect_build(conn).await;
        }
    }

    fn opts_for_names(names: &[&str]) -> Opts {
        Opts {
            crate_names: names.iter().map(ToString::to_string).collect(),
            yes: true,
            deleted_by: "admin".into(),
            message: None,
            availability_delay: 24,
        }
    }

    async fn crate_names(conn: &mut AsyncPgConnection) -> Vec<String> {
        let query = crates::table.select(crates::name).order(crates::name);
        assert_ok!(query.load(conn).await)
    }

    async fn deleted_crate_names(conn: &mut AsyncPgConnection) -> Vec<String> {
        let query = deleted_crates::table.select(deleted_crates::name);
        assert_ok!(query.order(deleted_crates::name).load(conn).await)
    }

    /// Returns one line with the type and data for each enqueued job.
    async fn enqueued_jobs(conn: &mut AsyncPgConnection) -> String {
        let columns = (background_jobs::job_type, background_jobs::data);
        let query = background_jobs::table.select(columns).order(columns);
        let jobs: Vec<(String, Value)> = assert_ok!(query.load(conn).await);

        let lines = jobs.iter().map(|(ty, data)| format!("{ty} {data}"));
        lines.collect::<Vec<_>>().join("\n")
    }

    #[tokio::test]
    async fn deletes_only_requested_crates() {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;
        create_crates(&mut conn, &["bar", "foo"]).await;

        assert_ok!(delete_crates(&mut conn, opts_for_names(&["foo"])).await);

        assert_eq!(crate_names(&mut conn).await, ["bar"]);
        assert_eq!(deleted_crate_names(&mut conn).await, ["foo"]);
        assert_snapshot!(enqueued_jobs(&mut conn).await, @r#"
        delete_crate_from_storage {"name":"foo"}
        sync_to_git_index {"krate":"foo"}
        sync_to_sparse_index {"krate":"foo"}
        "#);
    }

    /// The jobs clean up index entries and files that are left over from
    /// crates that no longer exist in the database.
    #[tokio::test]
    async fn enqueues_jobs_for_missing_crates() {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;
        create_crates(&mut conn, &["bar"]).await;

        assert_ok!(delete_crates(&mut conn, opts_for_names(&["foo"])).await);

        assert_eq!(crate_names(&mut conn).await, ["bar"]);
        assert!(deleted_crate_names(&mut conn).await.is_empty());
        assert_snapshot!(enqueued_jobs(&mut conn).await, @r#"
        delete_crate_from_storage {"name":"foo"}
        sync_to_git_index {"krate":"foo"}
        sync_to_sparse_index {"krate":"foo"}
        "#);
    }

    /// Another transaction holds a lock on `bar`, so its deletion runs into the
    /// lock timeout and the crate still exists after the command.
    #[tokio::test]
    async fn failed_database_deletion() {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;
        create_crates(&mut conn, &["bar", "foo"]).await;

        let set_timeout = diesel::sql_query("SET lock_timeout = '100ms'");
        assert_ok!(set_timeout.execute(&mut conn).await);

        let bar = crates::table.filter(crates::name.eq("bar"));
        let lock_bar = bar.select(crates::id).for_update();
        let opts = opts_for_names(&["bar", "foo"]);

        let mut other_conn = test_db.async_connect().await;
        let result = other_conn.transaction(async |other_conn| {
            lock_bar.execute(other_conn).await?;
            delete_crates(&mut conn, opts).await
        });
        let error = assert_err!(result.await);
        assert_snapshot!(error, @"Failed to delete crates from the database: bar");

        assert_eq!(crate_names(&mut conn).await, ["bar"]);
        assert_eq!(deleted_crate_names(&mut conn).await, ["foo"]);
        assert_snapshot!(enqueued_jobs(&mut conn).await, @r#"
        delete_crate_from_storage {"name":"foo"}
        sync_to_git_index {"krate":"foo"}
        sync_to_sparse_index {"krate":"foo"}
        "#);
    }

    /// Index paths are lowercase, so index sync jobs for `foobaz` would remove
    /// the index entry of `FooBaz`.
    #[tokio::test]
    async fn different_name_spelling() {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;
        create_crates(&mut conn, &["Foo-Bar", "FooBaz"]).await;

        let opts = opts_for_names(&["foo_bar", "foobaz"]);
        assert_ok!(delete_crates(&mut conn, opts).await);

        assert_eq!(crate_names(&mut conn).await, ["Foo-Bar", "FooBaz"]);
        assert!(deleted_crate_names(&mut conn).await.is_empty());
        assert_snapshot!(enqueued_jobs(&mut conn).await, @"");
    }
}
