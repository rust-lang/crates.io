use crate::schema::version_downloads;
use crate::worker::WorkerContext;
use crates_io_worker::BackgroundJob;
use diesel::prelude::*;
use diesel::sql_types::{BigInt, Integer, Nullable};
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use tracing::{info, instrument};

#[derive(Serialize, Deserialize)]
pub struct UpdateDownloads;

impl BackgroundJob for UpdateDownloads {
    const JOB_NAME: &'static str = "update_downloads";
    const DEDUPLICATED: bool = true;

    type Context = WorkerContext;

    async fn run(self, ctx: Self::Context) -> anyhow::Result<()> {
        let mut conn = ctx.deadpool.get().await?;
        Ok(update(&mut conn).await?)
    }
}

async fn update(conn: &mut AsyncPgConnection) -> QueryResult<()> {
    use diesel::dsl::now;
    use diesel::select;

    info!("Updating versions…");

    // After 45 minutes, we stop the batch updating process to avoid
    // triggering the long-running job alert. 15 minutes later, the job
    // will be started again by our cron service anyway.
    const TIME_LIMIT: Duration = Duration::from_secs(45 * 60);

    // We update the `downloads` columns in batches to a) avoid the
    // back and forth between the application and the database and b) avoid
    // holding locks on any of the involved tables for too long.
    const BATCH_SIZE: i64 = 5_000;

    // The number of crates per batch when syncing reverse dependencies.
    const SYNC_BATCH_SIZE: i64 = 1_000;

    let start_time = Instant::now();
    loop {
        let update_count = batch_update(BATCH_SIZE, conn).await?;
        info!("Updated {update_count} versions");
        if update_count < BATCH_SIZE {
            break;
        }

        if start_time.elapsed() > TIME_LIMIT {
            info!("Time limit reached, stopping batch update");
            break;
        }
    }

    info!("Finished updating versions");

    // The batches above can change a crate's downloads several times, so the
    // reverse dependencies are synced once afterwards.
    let sync_count = sync_reverse_dependencies(SYNC_BATCH_SIZE, conn).await?;
    info!("Updated {sync_count} reverse dependencies");

    // Anything older than 24 hours ago will be frozen and will not be queried
    // against again.
    diesel::update(version_downloads::table)
        .set(version_downloads::processed.eq(true))
        .filter(version_downloads::date.lt(diesel::dsl::date(now)))
        .filter(version_downloads::downloads.eq(version_downloads::counted))
        .filter(version_downloads::processed.eq(false))
        .execute(conn)
        .await?;
    info!("Finished freezing old version_downloads");

    define_sql_function!(fn refresh_recent_crate_downloads());

    select(refresh_recent_crate_downloads())
        .execute(conn)
        .await?;

    info!("Finished running refresh_recent_crate_downloads");

    Ok(())
}

#[instrument(skip_all)]
async fn batch_update(batch_size: i64, conn: &mut AsyncPgConnection) -> QueryResult<i64> {
    table! {
        /// Imaginary table to make Diesel happy when using the `sql_query` function.
        sql_query_results (count) {
            count -> BigInt,
        }
    }

    /// A helper struct for the result of the query.
    ///
    /// The result of `sql_query` can not be a tuple, so we have to define a
    /// proper struct for the result.
    #[derive(QueryableByName)]
    struct SqlQueryResult {
        count: i64,
    }

    let result = diesel::sql_query(include_str!("update_metadata.sql"))
        .bind::<BigInt, _>(batch_size)
        .get_result::<SqlQueryResult>(conn)
        .await?;

    Ok(result.count)
}

/// Copies the crate download counts to the `reverse_dependencies` table and
/// returns the number of updated rows.
///
/// Each batch of `batch_size` crates is a separate statement. Outside of a
/// transaction, its row locks are released when the statement finishes, so
/// publishes don't have to wait for the whole sync.
#[instrument(skip_all)]
async fn sync_reverse_dependencies(
    batch_size: i64,
    conn: &mut AsyncPgConnection,
) -> QueryResult<i64> {
    #[derive(QueryableByName)]
    struct Batch {
        #[diesel(sql_type = Nullable<Integer>)]
        last_crate_id: Option<i32>,
        #[diesel(sql_type = BigInt)]
        count: i64,
    }

    let mut last_crate_id = 0;
    let mut total_count = 0;
    loop {
        let batch = diesel::sql_query(include_str!("sync_reverse_dependencies.sql"))
            .bind::<Integer, _>(last_crate_id)
            .bind::<BigInt, _>(batch_size)
            .get_result::<Batch>(conn)
            .await?;

        total_count += batch.count;
        match batch.last_crate_id {
            Some(crate_id) => last_crate_id = crate_id,
            None => return Ok(total_count),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Crate, NewCrate, NewVersion, Version};
    use crate::schema::{crate_downloads, crates, reverse_dependencies, versions};
    use crates_io_test_db::TestDatabase;
    use crates_io_test_utils::builders::{CrateBuilder, UserBuilder, VersionBuilder};
    use diesel::sql_types::Timestamptz;
    use diesel_async::AsyncConnection;

    async fn user(conn: &mut AsyncPgConnection) -> i32 {
        UserBuilder::new("login").insert(conn).await.unwrap()
    }

    async fn crate_and_version(conn: &mut AsyncPgConnection, user_id: i32) -> (Crate, Version) {
        let krate = NewCrate {
            name: "foo",
            ..Default::default()
        }
        .create(conn, user_id)
        .await
        .unwrap();

        let version = NewVersion::builder(krate.id, "1.0.0")
            .published_by(user_id)
            .tar_sha256(&[0; 32])
            .build();

        let version = version.save(conn).await.unwrap();

        (krate, version)
    }

    #[tokio::test]
    async fn increment() {
        use diesel::dsl::*;

        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        let user_id = user(&mut conn).await;
        let (krate, version) = crate_and_version(&mut conn, user_id).await;
        insert_into(version_downloads::table)
            .values(version_downloads::version_id.eq(version.id))
            .execute(&mut conn)
            .await
            .unwrap();
        insert_into(version_downloads::table)
            .values((
                version_downloads::version_id.eq(version.id),
                version_downloads::date.eq(date(now - 1.day())),
                version_downloads::processed.eq(true),
            ))
            .execute(&mut conn)
            .await
            .unwrap();

        super::update(&mut conn).await.unwrap();

        let version_downloads = versions::table
            .find(version.id)
            .select(versions::downloads)
            .first(&mut conn)
            .await;
        assert_eq!(version_downloads, Ok(1));

        let crate_downloads = crate_downloads::table
            .find(krate.id)
            .select(crate_downloads::downloads)
            .first(&mut conn)
            .await;
        assert_eq!(crate_downloads, Ok(1));

        super::update(&mut conn).await.unwrap();

        let version_downloads = versions::table
            .find(version.id)
            .select(versions::downloads)
            .first(&mut conn)
            .await;
        assert_eq!(version_downloads, Ok(1));
    }

    #[tokio::test]
    async fn syncs_reverse_dependency_downloads() {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        let user_id = user(&mut conn).await;
        let target1 = CrateBuilder::new("target1", user_id)
            .expect_build(&mut conn)
            .await;
        let target2 = CrateBuilder::new("target2", user_id)
            .expect_build(&mut conn)
            .await;
        let version = VersionBuilder::new("1.0.0")
            .dependency(&target1, None)
            .dependency(&target2, None);
        let dependent = CrateBuilder::new("dependent", user_id)
            .version(version)
            .expect_build(&mut conn)
            .await;

        let version_id: i32 = versions::table
            .filter(versions::crate_id.eq(dependent.id))
            .select(versions::id)
            .first(&mut conn)
            .await
            .unwrap();
        diesel::insert_into(version_downloads::table)
            .values((
                version_downloads::version_id.eq(version_id),
                version_downloads::downloads.eq(3),
            ))
            .execute(&mut conn)
            .await
            .unwrap();

        super::update(&mut conn).await.unwrap();

        let dependent_downloads: Vec<i64> = reverse_dependencies::table
            .filter(reverse_dependencies::dependent_crate_id.eq(dependent.id))
            .select(reverse_dependencies::dependent_downloads)
            .load(&mut conn)
            .await
            .unwrap();
        assert_eq!(dependent_downloads, [3, 3]);
    }

    #[tokio::test]
    async fn syncs_reverse_dependencies_in_batches() {
        // Every crate gets its own batch.
        const BATCH_SIZE: i64 = 1;

        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        let user_id = user(&mut conn).await;

        // This crate has no dependencies, so the first batch updates no rows.
        let target = CrateBuilder::new("target", user_id)
            .expect_build(&mut conn)
            .await;

        for (name, downloads) in [("a", 30), ("b", 20)] {
            let version = VersionBuilder::new("1.0.0").dependency(&target, None);
            let dependent = CrateBuilder::new(name, user_id)
                .version(version)
                .expect_build(&mut conn)
                .await;

            diesel::update(crate_downloads::table.find(dependent.id))
                .set(crate_downloads::downloads.eq(downloads))
                .execute(&mut conn)
                .await
                .unwrap();
        }

        let count = sync_reverse_dependencies(BATCH_SIZE, &mut conn)
            .await
            .unwrap();
        assert_eq!(count, 2);

        let dependent_downloads: Vec<i64> = reverse_dependencies::table
            .order(reverse_dependencies::dependent_crate_id)
            .select(reverse_dependencies::dependent_downloads)
            .load(&mut conn)
            .await
            .unwrap();
        assert_eq!(dependent_downloads, [30, 20]);
    }

    #[tokio::test]
    async fn set_processed_true() {
        use diesel::dsl::*;

        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        let user_id = user(&mut conn).await;
        let (_, version) = crate_and_version(&mut conn, user_id).await;
        insert_into(version_downloads::table)
            .values((
                version_downloads::version_id.eq(version.id),
                version_downloads::downloads.eq(2),
                version_downloads::counted.eq(2),
                version_downloads::date.eq(date(now - 2.days())),
                version_downloads::processed.eq(false),
            ))
            .execute(&mut conn)
            .await
            .unwrap();
        super::update(&mut conn).await.unwrap();
        let processed = version_downloads::table
            .filter(version_downloads::version_id.eq(version.id))
            .select(version_downloads::processed)
            .first(&mut conn)
            .await;
        assert_eq!(processed, Ok(true));
    }

    #[tokio::test]
    async fn dont_process_recent_row() {
        use diesel::dsl::*;
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        let user_id = user(&mut conn).await;
        let (_, version) = crate_and_version(&mut conn, user_id).await;
        insert_into(version_downloads::table)
            .values((
                version_downloads::version_id.eq(version.id),
                version_downloads::downloads.eq(2),
                version_downloads::counted.eq(2),
                version_downloads::date.eq(date(now)),
                version_downloads::processed.eq(false),
            ))
            .execute(&mut conn)
            .await
            .unwrap();
        super::update(&mut conn).await.unwrap();
        let processed = version_downloads::table
            .filter(version_downloads::version_id.eq(version.id))
            .select(version_downloads::processed)
            .first(&mut conn)
            .await;
        assert_eq!(processed, Ok(false));
    }

    #[tokio::test]
    async fn increment_a_little() {
        use diesel::dsl::*;
        use diesel::update;

        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        let user_id = user(&mut conn).await;
        let (krate, version) = crate_and_version(&mut conn, user_id).await;
        update(versions::table)
            .set(versions::updated_at.eq(now.into_sql::<Timestamptz>() - 2.hours()))
            .execute(&mut conn)
            .await
            .unwrap();
        update(crates::table)
            .set(crates::updated_at.eq(now.into_sql::<Timestamptz>() - 2.hours()))
            .execute(&mut conn)
            .await
            .unwrap();
        insert_into(version_downloads::table)
            .values((
                version_downloads::version_id.eq(version.id),
                version_downloads::downloads.eq(2),
                version_downloads::counted.eq(1),
                version_downloads::date.eq(date(now)),
                version_downloads::processed.eq(false),
            ))
            .execute(&mut conn)
            .await
            .unwrap();
        insert_into(version_downloads::table)
            .values((
                version_downloads::version_id.eq(version.id),
                version_downloads::date.eq(date(now - 1.day())),
            ))
            .execute(&mut conn)
            .await
            .unwrap();

        let version_before: Version = Version::query()
            .find(version.id)
            .first(&mut conn)
            .await
            .unwrap();
        let krate_before: Crate = Crate::query()
            .filter(crates::id.eq(krate.id))
            .first(&mut conn)
            .await
            .unwrap();

        super::update(&mut conn).await.unwrap();

        let version2: Version = Version::query()
            .find(version.id)
            .first(&mut conn)
            .await
            .unwrap();
        assert_eq!(version2.downloads, 2);
        assert_eq!(version2.updated_at, version_before.updated_at);

        let krate2: Crate = Crate::query()
            .filter(crates::id.eq(krate.id))
            .first(&mut conn)
            .await
            .unwrap();
        assert_eq!(krate2.updated_at, krate_before.updated_at);

        let krate2_downloads: i64 = crate_downloads::table
            .find(krate.id)
            .select(crate_downloads::downloads)
            .first(&mut conn)
            .await
            .unwrap();
        assert_eq!(krate2_downloads, 2);

        super::update(&mut conn).await.unwrap();

        let version3: Version = Version::query()
            .find(version.id)
            .first(&mut conn)
            .await
            .unwrap();
        assert_eq!(version3.downloads, 2);
    }

    #[tokio::test]
    async fn set_processed_no_set_updated_at() {
        use diesel::dsl::*;
        use diesel::update;

        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        let user_id = user(&mut conn).await;
        let (_, version) = crate_and_version(&mut conn, user_id).await;

        // Wrap the test body in a transaction so `now` resolves to the same
        // value across every query inside it.
        conn.transaction(async |conn| {
            update(versions::table)
                .set(versions::updated_at.eq(now.into_sql::<Timestamptz>() - 2.days()))
                .execute(conn)
                .await?;
            update(crates::table)
                .set(crates::updated_at.eq(now.into_sql::<Timestamptz>() - 2.days()))
                .execute(conn)
                .await?;
            insert_into(version_downloads::table)
                .values((
                    version_downloads::version_id.eq(version.id),
                    version_downloads::downloads.eq(2),
                    version_downloads::counted.eq(2),
                    version_downloads::date.eq(date(now - 2.days())),
                    version_downloads::processed.eq(false),
                ))
                .execute(conn)
                .await?;

            super::update(conn).await?;

            let versions_changed: bool = versions::table
                .select(versions::updated_at.ne(now.into_sql::<Timestamptz>() - 2.days()))
                .get_result(conn)
                .await?;
            let crates_changed: bool = crates::table
                .select(crates::updated_at.ne(now.into_sql::<Timestamptz>() - 2.days()))
                .get_result(conn)
                .await?;
            assert!(!versions_changed);
            assert!(!crates_changed);
            Ok::<_, diesel::result::Error>(())
        })
        .await
        .unwrap();
    }
}
