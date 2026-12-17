use crate::schema::{background_jobs, default_versions};
use crate::util::errors::AppResult;
use diesel::data_types::PgInterval;
use diesel::dsl::{count_star, min, now, sum};
use diesel::prelude::*;
use diesel::sql_types::Interval;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use jiff::SignedDuration;
use std::collections::HashMap;

/// A complete snapshot of service-level metrics queried from the database.
#[derive(Debug)]
pub struct ServiceMetricsSnapshot {
    /// Number of crates that currently exist, without deleted crates.
    pub crates_total: i64,

    /// Number of versions that currently exist, including yanked versions but
    /// without deleted versions.
    pub versions_total: i64,

    /// Outstanding background jobs grouped by `(priority, job)`.
    pub background_jobs: HashMap<(String, String), BackgroundJobStats>,
}

/// Measurements of outstanding jobs in one job type and priority group.
#[derive(Debug)]
pub struct BackgroundJobStats {
    /// Number of jobs, including those currently running.
    pub count: i64,

    /// Time since the oldest job was enqueued, negative for future timestamps.
    pub oldest_age: SignedDuration,
}

impl ServiceMetricsSnapshot {
    /// Loads a complete snapshot from the database.
    ///
    /// # Errors
    ///
    /// Returns an error if one of the database queries fails.
    pub async fn load(conn: &mut AsyncPgConnection) -> AppResult<Self> {
        // `default_versions` has one row per crate, and a database trigger keeps
        // `num_versions` up to date. Counting the rows of `versions` instead would
        // read most of that much larger table.
        let (crates_total, versions_total) = default_versions::table
            .select((count_star(), sum(default_versions::num_versions)))
            .first::<(i64, Option<i64>)>(conn)
            .await?;

        // `SUM()` returns `NULL` if there are no rows.
        let versions_total = versions_total.unwrap_or(0);

        // Diesel only implements timestamp-minus-interval subtraction directly.
        diesel::infix_operator!(TimestampDifference, " - ", Interval, backend: diesel::pg::Pg);
        let oldest_created_at = min(background_jobs::created_at).assume_not_null();
        let oldest_age = TimestampDifference::new(now, oldest_created_at);

        let queued_jobs = background_jobs::table
            .group_by((background_jobs::job_type, background_jobs::priority))
            .select((
                background_jobs::job_type,
                background_jobs::priority,
                count_star(),
                oldest_age,
            ))
            .load::<(String, i16, i64, PgInterval)>(conn)
            .await?;

        let background_jobs = queued_jobs
            .into_iter()
            .map(|(job, priority, count, oldest_age)| {
                let oldest_age = interval_to_duration(oldest_age);
                let stats = BackgroundJobStats { count, oldest_age };
                ((priority.to_string(), job), stats)
            })
            .collect();

        Ok(Self {
            crates_total,
            versions_total,
            background_jobs,
        })
    }
}

/// Converts the result of a timestamp subtraction to a duration.
///
/// Postgres expresses timestamp differences as days of exactly 24 hours plus a
/// time of day and never sets the months part.
fn interval_to_duration(interval: PgInterval) -> SignedDuration {
    let days = SignedDuration::from_hours(24 * i64::from(interval.days));
    days + SignedDuration::from_micros(interval.microseconds)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{crates, versions};
    use crates_io_test_db::TestDatabase;
    use crates_io_test_utils::builders::{CrateBuilder, UserBuilder};
    use diesel_async::AsyncConnection;

    #[tokio::test]
    async fn loads_crate_and_version_totals() -> anyhow::Result<()> {
        async fn totals(conn: &mut AsyncPgConnection) -> anyhow::Result<(i64, i64)> {
            let snapshot = ServiceMetricsSnapshot::load(conn).await;
            let snapshot = snapshot.map_err(|error| anyhow::anyhow!("{error}"))?;
            Ok((snapshot.crates_total, snapshot.versions_total))
        }

        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;
        assert_eq!(totals(&mut conn).await?, (0, 0));

        let user_id = UserBuilder::new("user").insert(&conn).await?;
        let foo = CrateBuilder::new("foo", user_id)
            .version("1.0.0")
            .version("1.1.0")
            .version("2.0.0")
            .build(&mut conn)
            .await?;
        CrateBuilder::new("bar", user_id)
            .version("0.1.0")
            .version("0.2.0")
            .build(&mut conn)
            .await?;
        assert_eq!(totals(&mut conn).await?, (2, 5));

        let version = versions::table
            .filter(versions::crate_id.eq(foo.id))
            .filter(versions::num.eq("1.0.0"));
        diesel::delete(version).execute(&mut conn).await?;
        assert_eq!(totals(&mut conn).await?, (2, 4));

        diesel::delete(crates::table.find(foo.id))
            .execute(&mut conn)
            .await?;
        assert_eq!(totals(&mut conn).await?, (1, 2));

        Ok(())
    }

    #[tokio::test]
    async fn loads_background_job_ages() -> AppResult<()> {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;
        let snapshot = ServiceMetricsSnapshot::load(&mut conn).await?;
        assert!(snapshot.background_jobs.is_empty());

        let jobs = "INSERT INTO background_jobs (job_type, priority, data, created_at) VALUES
             ('job_a', 0, '{}', now() - interval '60.5 seconds'),
             ('job_a', 0, '{}', now() - interval '10 seconds'),
             ('job_a', -1, '{}', now() - interval '120 seconds'),
             ('job_b', 0, '{}', now() - interval '2 days'),
             ('job_b', 10, '{}', now() + interval '1 hour')";

        let snapshot = conn
            .transaction(async |conn| {
                diesel::sql_query(jobs).execute(conn).await?;
                ServiceMetricsSnapshot::load(conn).await
            })
            .await?;

        assert_eq!(snapshot.background_jobs.len(), 4);

        for (priority, job, count, age_ms) in [
            ("0", "job_a", 2, 60_500),
            ("-1", "job_a", 1, 120_000),
            ("0", "job_b", 1, 172_800_000),
            ("10", "job_b", 1, -3_600_000),
        ] {
            let queue = &snapshot.background_jobs[&(priority.into(), job.into())];
            assert_eq!(queue.count, count);
            assert_eq!(queue.oldest_age, SignedDuration::from_millis(age_ms));
        }

        Ok(())
    }
}
