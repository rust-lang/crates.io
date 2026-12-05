//! Runs enqueued background jobs
//!
//! This binary will loop until it receives `SIGINT` or `SIGTERM`, after which
//! it stops claiming jobs and gives running jobs a grace period to finish. It
//! will run all jobs in the background queue, waiting for a Postgres `NOTIFY`
//! (or polling once per second as a fallback) whenever the queue is empty. If we
//! are unable to spawn workers to run jobs (either because we couldn't connect
//! to the DB, an error occurred while loading, or we just never heard back from
//! the worker thread), we will rebuild the runner and try again up to 5 times.
//! After the 5th occurrence, we will panic.
//!
//! Usage:
//!      cargo run -- background-worker

use crate::server::shutdown_signal;
use anyhow::{Context, anyhow};
use crates_io::Emails;
use crates_io::cloudfront::CloudFront;
use crates_io::config::SharedConfig;
use crates_io::db;
use crates_io::metrics::consts::METER_NAME;
use crates_io::metrics::{WorkerMetrics, meter_provider};
use crates_io::ssh;
use crates_io::storage::Storage;
use crates_io::worker::{
    QUEUE_BACKFILL, QUEUE_CLOUDFRONT, QUEUE_DOWNLOADS, QUEUE_REPOSITORY, RunnerExt, WorkerContext,
};
use crates_io_docs_rs::RealDocsRsClient;
use crates_io_env_vars::{required_var, var, var_bool, var_parsed};
use crates_io_fastly::Fastly;
use crates_io_github::{GitHubClient, RealGitHubClient};
use crates_io_github_app::{GitHubApp, GitHubAppClient};
use crates_io_index::RepositoryConfig;
use crates_io_og_image::OgImageGenerator;
use crates_io_team_repo::TeamRepoImpl;
use crates_io_worker::Runner;
use crates_io_zulip::RealZulipClient;
use object_store::prefix::PrefixStore;
use reqwest::Client;
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;
use url::Url;

const DEFAULT_POOL_SIZE: usize = 10;

/// Heroku sends `SIGKILL` 30 seconds after `SIGTERM`, so this leaves some time
/// to abort the remaining jobs and flush telemetry.
const SHUTDOWN_GRACE_PERIOD: Duration = Duration::from_secs(20);

pub fn run(mut config: SharedConfig) -> anyhow::Result<()> {
    info!("Booting runner");

    // Override the pool size for the background worker
    config.db.primary.pool_size = var_parsed("DB_WORKER_POOL_SIZE")?.unwrap_or(DEFAULT_POOL_SIZE);

    // We run some long-running queries in the background worker, so we need to
    // increase the statement timeout a bit…
    config.db.primary.statement_timeout = Duration::from_secs(4 * 60 * 60);

    let meter_provider = meter_provider(&config);
    let meter = meter_provider.meter(METER_NAME);
    let worker_metrics = WorkerMetrics::new(&meter);

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("Failed to initialize tokio runtime")?;

    if config.db.are_all_read_only() {
        loop {
            warn!(
                "Cannot run background jobs with a read-only pool. Please scale background_worker \
                to 0 processes until the leader database is available."
            );
            sleep(Duration::from_secs(60));
        }
    }

    if var_bool("HEROKU")?.unwrap_or(false) {
        ssh::write_known_hosts_file()?;
    }

    let repository_config = RepositoryConfig::from_environment()?;

    let user_agent = crates_io_version::user_agent();
    let http_client = Client::builder().user_agent(user_agent).build()?;

    let cloudfront = CloudFront::from_environment();
    let storage = Arc::new(Storage::from_config(&config.storage));

    let downloads_archive_store = PrefixStore::new(storage.as_inner(), "archive/version-downloads");
    let downloads_archive_store = Box::new(downloads_archive_store);

    let emails = Emails::from_environment(&config);

    let fastly = config
        .fastly
        .as_ref()
        .map(|config| Fastly::new(config.api_token.clone()));

    let team_repo = TeamRepoImpl::default();

    let docs_rs = RealDocsRsClient::from_environment().map(|cl| Box::new(cl) as _);

    let zulip = config.zulip.as_ref().map(|config| {
        let client = RealZulipClient::builder()
            .bot_email(&config.bot_email)
            .api_key(config.api_key.clone())
            .build();

        Box::new(client) as _
    });

    let github: Arc<dyn GitHubClient> = Arc::new(RealGitHubClient::new(http_client));
    let index_sync_github_app = build_index_sync_github_app(config.index_archive_url.as_ref())?;
    let sync_github_app = build_sync_github_app()?;

    let deadpool = db::create_pool(&config.db.primary);
    worker_metrics.track_db_pool("worker", &deadpool);

    let ctx = WorkerContext::builder()
        .config(Arc::new(config))
        .metrics(worker_metrics)
        .repository_config(repository_config)
        .maybe_cloudfront(cloudfront)
        .maybe_fastly(fastly)
        .storage(storage)
        .downloads_archive_store(downloads_archive_store)
        .deadpool(deadpool.clone())
        .emails(emails)
        .maybe_docs_rs(docs_rs)
        .maybe_zulip(zulip)
        .team_repo(Box::new(team_repo))
        .maybe_index_sync_github_app(index_sync_github_app)
        .maybe_sync_github_app(sync_github_app)
        .github(github)
        .og_image_generator(OgImageGenerator::from_environment()?.with_oxipng())
        .build();

    std::thread::spawn({
        let ctx = ctx.clone();
        move || {
            if let Err(err) = ctx.lock_index() {
                warn!("Failed to clone index: {err:#}");
            };
        }
    });

    let runner = Runner::new(deadpool, ctx.clone())
        .configure_default_queue(|queue| queue.num_workers(5))
        .configure_queue(QUEUE_DOWNLOADS, |queue| queue.num_workers(1))
        .configure_queue(QUEUE_REPOSITORY, |queue| queue.num_workers(1))
        .configure_queue(QUEUE_CLOUDFRONT, |queue| queue.num_workers(1))
        .configure_queue(QUEUE_BACKFILL, |queue| {
            queue.num_workers(ctx.config.backfill_workers)
        })
        .register_crates_io_job_types();

    let result = runtime.block_on(async {
        let mut handle = runner.start();
        crates_io::metrics::collector::spawn(ctx.deadpool.clone(), ctx.metrics.clone());

        info!("Runner booted, running jobs");
        tokio::select! {
            _ = handle.wait_for_shutdown() => {
                Err(anyhow!("All background workers stopped unexpectedly"))
            }
            _ = shutdown_signal() => {
                handle.shutdown(SHUTDOWN_GRACE_PERIOD).await;
                Ok(())
            }
        }
    });

    // Dropping the runtime would wait for `spawn_blocking()` work of aborted
    // jobs, which can take longer than the time left until `SIGKILL`.
    runtime.shutdown_background();

    info!("Runner has shut down");
    result
}

/// Builds the GitHub App client used to authenticate the archive index
/// push. Returns `None` when `GIT_ARCHIVE_REPO_URL` is unset, in which
/// case no archive push happens and no credentials are needed.
///
/// When the archive URL *is* set, both `GH_INDEX_SYNC_APP_CLIENT_ID`
/// and `GH_INDEX_SYNC_APP_PRIVATE_KEY` must also be present, and the
/// archive URL must include an `<org>` path segment.
fn build_index_sync_github_app(
    archive_url: Option<&Url>,
) -> anyhow::Result<Option<Arc<dyn GitHubApp>>> {
    let Some(archive_url) = archive_url else {
        return Ok(None);
    };

    let org = archive_url
        .path_segments()
        .and_then(|mut segments| segments.next())
        .filter(|segment| !segment.is_empty())
        .ok_or_else(|| anyhow!("GIT_ARCHIVE_REPO_URL is missing the org path segment"))?;

    let client_id = required_var("GH_INDEX_SYNC_APP_CLIENT_ID")?;
    let pem = required_var("GH_INDEX_SYNC_APP_PRIVATE_KEY")?;

    let client = GitHubAppClient::new(&client_id, &pem, org)?;
    Ok(Some(Arc::new(client)))
}

/// Builds the GitHub App client used to authenticate requests to
/// the users API. Returns `None` when `GH_SYNC_APP_CLIENT_ID` is unset. When it
/// is set, `GH_SYNC_APP_ORG` and `GH_SYNC_APP_PRIVATE_KEY` must also be present.
fn build_sync_github_app() -> anyhow::Result<Option<Arc<dyn GitHubApp>>> {
    let Some(client_id) = var("GH_SYNC_APP_CLIENT_ID")? else {
        return Ok(None);
    };

    let pem = required_var("GH_SYNC_APP_PRIVATE_KEY")?;
    let org = required_var("GH_SYNC_APP_ORG")?;

    let client = GitHubAppClient::new(&client_id, &pem, &org)?;
    Ok(Some(Arc::new(client)))
}
