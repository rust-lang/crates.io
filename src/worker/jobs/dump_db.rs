use crate::storage::StorageKey;
use crate::tasks::spawn_blocking;
use crate::worker::WorkerContext;
use crates_io_database::models::CloudFrontDistribution;
use crates_io_database_dump::{DumpDirectory, create_tarball, create_zip};
use crates_io_worker::BackgroundJob;
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Instant;
use tracing::{info, warn};

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct DumpDb {
    /// Optional Postgres schema to restrict the dump to. `None` (the
    /// production default) dumps every schema in the database. The test
    /// harness sets this to the per-test schema so `pg_dump` doesn't race
    /// with concurrent test schemas.
    #[serde(default)]
    schema: Option<String>,
}

impl DumpDb {
    /// Convenience constructor that scopes the dump to a single Postgres
    /// schema.
    pub fn for_schema(schema: impl Into<String>) -> Self {
        Self {
            schema: Some(schema.into()),
        }
    }
}

impl BackgroundJob for DumpDb {
    const JOB_NAME: &'static str = "dump_db";
    const DEDUPLICATED: bool = true;

    type Context = WorkerContext;

    /// Creates CSV dumps of the public information in the database, wraps them in a
    /// tarball and uploads to S3.
    async fn run(self, ctx: Self::Context) -> anyhow::Result<()> {
        let db_config = &ctx.config.db;
        let db_pool_config = db_config.replica.as_ref().unwrap_or(&db_config.primary);
        let database_url = db_pool_config.url.clone();
        let postgres_bin_dir = ctx.config.postgres_bin_dir.clone();
        let schema = self.schema;

        let directory = spawn_blocking(move || {
            let directory = DumpDirectory::create(postgres_bin_dir)?;

            info!("Exporting database…");
            directory.populate(database_url.expose_secret(), schema.as_deref())?;

            anyhow::Ok(directory)
        })
        .await??;

        info!(path = ?directory.path(), "Creating tarball…");
        let tarball_prefix = PathBuf::from(directory.timestamp.strftime("%F-%H%M%S").to_string());
        let tarball = create_tarball(directory.path(), &tarball_prefix).await?;

        info!(path = ?directory.path(), "Creating zip file…");
        let zip = create_zip(directory.path()).await?;

        // Free the disk space of the export before the uploads.
        drop(directory);

        info!("Uploading tarball…");
        let tar_key = StorageKey::DbDumpTar;
        let tar_file = tokio::fs::File::open(tarball.path()).await?;
        let size = tar_file.metadata().await?.len();
        let upload_start = Instant::now();
        ctx.storage.upload_stream(&tar_key, tar_file).await?;
        let upload_duration = upload_start.elapsed();
        ctx.metrics.record_db_dump("tar.gz", size, upload_duration);
        info!("Database dump tarball uploaded");

        info!("Invalidating CDN caches…");
        let conn = ctx.deadpool.get().await?;
        let dist = CloudFrontDistribution::Static;

        if let Err(error) = ctx.invalidate_cdns(&conn, dist, &tar_key.cdn_path()).await {
            warn!("Failed to invalidate CDN caches: {error:#}");
        }

        info!("Uploading zip file…");
        let zip_key = StorageKey::DbDumpZip;
        let zip_file = tokio::fs::File::open(zip.path()).await?;
        let size = zip_file.metadata().await?.len();
        let upload_start = Instant::now();
        ctx.storage.upload_stream(&zip_key, zip_file).await?;
        let upload_duration = upload_start.elapsed();
        ctx.metrics.record_db_dump("zip", size, upload_duration);
        info!("Database dump zip file uploaded");

        info!("Invalidating CDN caches…");
        if let Err(error) = ctx.invalidate_cdns(&conn, dist, &zip_key.cdn_path()).await {
            warn!("Failed to invalidate CDN caches: {error:#}");
        }

        Ok(())
    }
}
