use anyhow::Context;
use crates_io::db;
use crates_io::models::{Version, VersionNotableFiles};
use crates_io::schema::{crates, readme_renderings, versions};
use std::sync::Arc;

use crates_io::storage::{Storage, StorageKey};
use crates_io::tasks::spawn_blocking;
use crates_io_cargo_toml::notable_files::NotableFilesAnalysis;
use crates_io_crate_zip::Manifest as ZipManifest;
use crates_io_markdown::text_to_html;
use diesel::prelude::*;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::Offset;

#[derive(clap::Parser, Debug)]
#[command(
    name = "render-readmes",
    about = "Iterates over every crate versions ever uploaded and (re-)renders their \
        readme using the readme renderer from the crates_io crate.",
    after_help = "Warning: this can take a lot of time."
)]
pub struct Opts {
    /// How many versions should be queried and processed at a time.
    #[arg(long, default_value = "25")]
    page_size: usize,

    /// Only rerender readmes that are older than this date.
    #[arg(long)]
    older_than: Option<String>,

    /// Only rerender readmes for the specified crate.
    #[arg(long = "crate")]
    crate_name: Option<String>,
}

pub async fn run(opts: Opts) -> anyhow::Result<()> {
    let mut conn = db::oneoff_connection()
        .await
        .context("Failed to connect to the database")?;

    let storage = Arc::new(Storage::from_environment());

    let summary = render_readmes(&mut conn, storage, opts).await?;

    println!("Rendered:             {}", summary.rendered);
    println!("Empty README:         {}", summary.empty);
    println!("No README:            {}", summary.no_readme);
    println!("README not packaged:  {}", summary.missing_readme);
    println!("Not analyzed yet:     {}", summary.not_analyzed);
    println!("Failed analysis:      {}", summary.failed_analysis);
    println!("Failed:               {}", summary.failed);

    Ok(())
}

/// Number of versions per rendering outcome.
#[derive(Debug, Default)]
struct Summary {
    /// The rendered README was uploaded.
    rendered: usize,
    /// The README rendered to an empty string and was not uploaded.
    empty: usize,
    /// The package has no README.
    no_readme: usize,
    /// The manifest declares a README that is not part of the package.
    missing_readme: usize,
    /// The notable files of the version have not been analyzed yet.
    not_analyzed: usize,
    /// The notable files analysis failed permanently.
    failed_analysis: usize,
    /// The README could not be fetched, rendered or uploaded.
    failed: usize,
}

/// Renders and uploads the readmes of all versions selected by `opts`.
async fn render_readmes(
    conn: &mut AsyncPgConnection,
    storage: Arc<Storage>,
    opts: Opts,
) -> anyhow::Result<Summary> {
    let start_time = Timestamp::now();

    let older_than = if let Some(ref time) = opts.older_than {
        let time = DateTime::strptime("%F %T", time)
            .context("Could not parse --older-than argument as a time")?;
        Offset::UTC.to_timestamp(time)?
    } else {
        start_time
    };

    println!("Start time:                   {start_time}");
    println!("Rendering readmes older than: {older_than}");

    let mut query = versions::table
        .inner_join(crates::table)
        .left_outer_join(readme_renderings::table)
        .filter(
            readme_renderings::rendered_at
                .lt(older_than)
                .or(readme_renderings::version_id.is_null()),
        )
        .select(versions::id)
        .into_boxed();

    if let Some(crate_name) = opts.crate_name {
        println!("Rendering readmes for {crate_name}");
        query = query.filter(crates::name.eq(crate_name));
    }

    let version_ids: Vec<i32> = query
        .load(conn)
        .await
        .context("error loading version ids")?;

    let total_versions = version_ids.len();
    println!("Rendering {total_versions} versions");

    let page_size = opts.page_size;
    let total_pages = total_versions.div_ceil(page_size);

    let mut summary = Summary::default();

    for (page_num, version_ids_chunk) in version_ids.chunks(page_size).enumerate() {
        println!(
            "= Page {} of {} ==================================",
            page_num + 1,
            total_pages
        );

        let versions: Vec<(Version, String, Option<VersionNotableFiles>)> = versions::table
            .inner_join(crates::table)
            .filter(versions::id.eq_any(version_ids_chunk))
            .select((Version::as_select(), crates::name, versions::notable_files))
            .load(conn)
            .await
            .context("error loading versions")?;

        let mut tasks = Vec::with_capacity(page_size);
        for (version, krate_name, notable_files) in versions {
            let version_id = version.id;
            let label = format!("{krate_name}-{}", version.num);

            let notable_files = match notable_files {
                Some(VersionNotableFiles(NotableFilesAnalysis::Success(files))) => files,
                Some(VersionNotableFiles(NotableFilesAnalysis::Error { .. })) => {
                    println!("[{label}] Skipping, notable files analysis failed");
                    summary.failed_analysis += 1;
                    continue;
                }
                None => {
                    println!("[{label}] Skipping, notable files not analyzed yet");
                    summary.not_analyzed += 1;
                    continue;
                }
            };

            let Some(readme) = notable_files.readme else {
                summary.no_readme += 1;
                continue;
            };
            let path = readme.path;
            if !readme.exists {
                println!("[{label}] Skipping, `{path}` is not in the package");
                summary.missing_readme += 1;
                continue;
            }

            println!("[{label}] Rendering README...");

            let storage = storage.clone();
            let handle = tokio::spawn(async move {
                let readme = get_readme(&storage, &version, &krate_name, path).await?;
                if readme.is_empty() {
                    return Ok(false);
                }

                let key = StorageKey::for_readme(&krate_name, &version.num);
                storage
                    .upload(&key, readme.into())
                    .await
                    .context("Failed to upload rendered README file to S3")?;

                Ok::<_, anyhow::Error>(true)
            });
            tasks.push((version_id, label, handle));
        }
        for (version_id, label, handle) in tasks {
            match handle.await {
                Err(err) => {
                    println!("[{label}] Task panicked: {err:?}");
                    summary.failed += 1;
                }
                Ok(Err(err)) => {
                    println!("[{label}] Task failed: {err:?}");
                    summary.failed += 1;
                }
                Ok(Ok(true)) => {
                    summary.rendered += 1;

                    // The version might have been deleted in the meantime.
                    if let Err(err) = Version::record_readme_rendering(version_id, conn).await {
                        println!("[{label}] Couldn't record rendering time: {err:?}");
                    }
                }
                Ok(Ok(false)) => summary.empty += 1,
            }
        }
    }

    Ok(summary)
}

/// Renders the README file at `path` from the ZIP source archive of a version.
async fn get_readme(
    storage: &Storage,
    version: &Version,
    krate_name: &str,
    path: String,
) -> anyhow::Result<String> {
    let key = StorageKey::for_crate_zip_manifest(krate_name, &version.num);
    let json = storage.download(&key).await;
    let json = json.context("Failed to download ZIP manifest")?;
    let zip_manifest: ZipManifest =
        serde_json::from_slice(&json).context("Failed to parse ZIP manifest")?;

    let file = zip_manifest.files.iter().find(|file| file.path == path);
    let file = file.with_context(|| format!("Failed to find `{path}` in ZIP manifest"))?;

    let key = StorageKey::for_crate_zip(krate_name, &version.num);
    let compressed = storage.download_range(&key, file.data_range()?).await;
    let compressed = compressed.with_context(|| format!("Failed to download `{path}`"))?;
    let bytes = file.decode(&compressed)?;
    let text = String::from_utf8(bytes).with_context(|| format!("`{path}` is not valid UTF-8"))?;

    // pkg_path_in_vcs Unsupported from admin::render_readmes. See #4095
    // Would need access to cargo_vcs_info
    let pkg_path_in_vcs = None;

    let repository = version.repository.clone();
    let render = move || text_to_html(&text, &path, repository.as_deref(), pkg_path_in_vcs);
    Ok(spawn_blocking(render).await?)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use claims::{assert_err, assert_ok, assert_some};
    use crates_io::storage::StorageConfig;
    use crates_io_crate_zip::build_zip;
    use crates_io_tarball::{TarballBuilder, TarballCompatibility, TarballPolicy, process_tarball};
    use crates_io_test_db::TestDatabase;
    use crates_io_test_utils::builders::{CrateBuilder, UserBuilder};
    use insta::assert_compact_debug_snapshot;
    use serde_json::{Value, json};
    use std::io::Cursor;

    const OPTS: Opts = Opts {
        page_size: 25,
        older_than: None,
        crate_name: None,
    };

    /// Saves the version described by the manifest and uploads its crate file.
    ///
    /// `root` is the root directory in the tarball, for example `foo-1.0.0`.
    async fn publish(
        conn: &mut AsyncPgConnection,
        storage: &Storage,
        root: &str,
        tarball: Vec<u8>,
    ) {
        let policy = TarballPolicy {
            unpack_size: 1024 * 1024,
            entries: None,
            metadata_file_size: 1024 * 1024,
            compatibility: TarballCompatibility::Strict,
        };
        let info = assert_ok!(process_tarball(root, &*tarball, policy).await);
        let package = assert_some!(info.manifest.package);
        let name = package.name;
        let version = assert_some!(package.version).as_local().unwrap();
        let repository = package.repository.map(|it| it.as_local().unwrap());
        let notable_files = VersionNotableFiles(info.notable_files.into());

        let user_id = assert_ok!(UserBuilder::new("foo").insert(conn).await);
        CrateBuilder::new(&name, user_id)
            .version(version.as_str())
            .expect_build(conn)
            .await;

        let update = diesel::update(versions::table).set((
            versions::repository.eq(repository),
            versions::notable_files.eq(notable_files),
        ));
        assert_ok!(update.execute(conn).await);

        let mut zip = Cursor::new(Vec::new());
        let zip_manifest = build_zip(&mut Cursor::new(&tarball), Default::default(), &mut zip);
        let zip_manifest = assert_ok!(serde_json::to_vec(&assert_ok!(zip_manifest)));

        let key = StorageKey::for_crate_file(&name, &version);
        assert_ok!(storage.upload(&key, tarball.into()).await);

        let key = StorageKey::for_crate_zip(&name, &version);
        assert_ok!(storage.upload(&key, zip.into_inner().into()).await);

        let key = StorageKey::for_crate_zip_manifest(&name, &version);
        assert_ok!(storage.upload(&key, zip_manifest.into()).await);
    }

    /// Runs the command for a `foo-0.0.1` crate file and returns the uploaded README.
    async fn render_crate_file(tarball: Vec<u8>) -> Option<String> {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;
        let storage = Arc::new(Storage::from_config(&StorageConfig::in_memory()));
        publish(&mut conn, &storage, "foo-0.0.1", tarball).await;

        assert_ok!(render_readmes(&mut conn, storage.clone(), OPTS).await);

        let key = StorageKey::for_readme("foo", "0.0.1");
        let html = storage.download(&key).await.ok()?;
        Some(assert_ok!(String::from_utf8(html.into())))
    }

    #[tokio::test]
    async fn does_not_record_failed_versions() {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        let manifest = b"[package]\nname = \"foo\"\nversion = \"1.0.0\"";
        let tarball = TarballBuilder::new()
            .add_file("foo-1.0.0/Cargo.toml", manifest)
            .add_file("foo-1.0.0/README.md", b"readme")
            .build();
        let storage = Arc::new(Storage::from_config(&StorageConfig::in_memory()));
        publish(&mut conn, &storage, "foo-1.0.0", tarball).await;
        assert_ok!(storage.delete_all_crate_files("foo").await);

        let summary = assert_ok!(render_readmes(&mut conn, storage, OPTS).await);
        assert_compact_debug_snapshot!(summary, @"Summary { rendered: 0, empty: 0, no_readme: 0, missing_readme: 0, not_analyzed: 0, failed_analysis: 0, failed: 1 }");

        let query = readme_renderings::table.count();
        let recorded: i64 = assert_ok!(query.get_result(&mut conn).await);
        assert_eq!(recorded, 0);
    }

    #[tokio::test]
    async fn uploads_and_records_rendered_readme() {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        let tarball = TarballBuilder::new()
            .add_file(
                "foo-1.0.0/Cargo.toml",
                b"[package]\nname = \"foo\"\nversion = \"1.0.0\"",
            )
            .add_file("foo-1.0.0/README.md", b"readme")
            .build();
        let storage = Arc::new(Storage::from_config(&StorageConfig::in_memory()));
        publish(&mut conn, &storage, "foo-1.0.0", tarball).await;

        let summary = assert_ok!(render_readmes(&mut conn, storage.clone(), OPTS).await);
        assert_compact_debug_snapshot!(summary, @"Summary { rendered: 1, empty: 0, no_readme: 0, missing_readme: 0, not_analyzed: 0, failed_analysis: 0, failed: 0 }");

        let key = StorageKey::for_readme("foo", "1.0.0");
        let html = assert_ok!(storage.download(&key).await);
        assert_eq!(html, "<p>readme</p>\n");

        let query = readme_renderings::table.count();
        let recorded: i64 = assert_ok!(query.get_result(&mut conn).await);
        assert_eq!(recorded, 1);
    }

    #[tokio::test]
    async fn does_not_upload_or_record_empty_readme() {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        let manifest = b"[package]\nname = \"foo\"\nversion = \"1.0.0\"";
        let tarball = TarballBuilder::new()
            .add_file("foo-1.0.0/Cargo.toml", manifest)
            .add_file("foo-1.0.0/README.md", b"")
            .build();
        let storage = Arc::new(Storage::from_config(&StorageConfig::in_memory()));
        publish(&mut conn, &storage, "foo-1.0.0", tarball).await;

        let summary = assert_ok!(render_readmes(&mut conn, storage.clone(), OPTS).await);
        assert_compact_debug_snapshot!(summary, @"Summary { rendered: 0, empty: 1, no_readme: 0, missing_readme: 0, not_analyzed: 0, failed_analysis: 0, failed: 0 }");

        let key = StorageKey::for_readme("foo", "1.0.0");
        assert_err!(storage.download(&key).await);

        let query = readme_renderings::table.count();
        let recorded: i64 = assert_ok!(query.get_result(&mut conn).await);
        assert_eq!(recorded, 0);
    }

    #[tokio::test]
    async fn test_render_pkg_readme() {
        let serialized_archive = TarballBuilder::new()
            .add_file(
                "foo-0.0.1/Cargo.toml",
                br#"
[package]
name = "foo"
version = "0.0.1"
readme = "README.md"
"#,
            )
            .add_file("foo-0.0.1/README.md", b"readme")
            .build();

        let result = render_crate_file(serialized_archive).await.unwrap();
        assert!(result.contains("readme"))
    }

    #[tokio::test]
    async fn test_render_pkg_no_readme() {
        let serialized_archive = TarballBuilder::new()
            .add_file(
                "foo-0.0.1/Cargo.toml",
                br#"
[package]
name = "foo"
version = "0.0.1"
"#,
            )
            .build();

        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;
        let storage = Arc::new(Storage::from_config(&StorageConfig::in_memory()));
        publish(&mut conn, &storage, "foo-0.0.1", serialized_archive).await;

        let summary = assert_ok!(render_readmes(&mut conn, storage, OPTS).await);
        assert_compact_debug_snapshot!(summary, @"Summary { rendered: 0, empty: 0, no_readme: 1, missing_readme: 0, not_analyzed: 0, failed_analysis: 0, failed: 0 }");
    }

    #[tokio::test]
    async fn test_render_pkg_implicit_readme() {
        let serialized_archive = TarballBuilder::new()
            .add_file(
                "foo-0.0.1/Cargo.toml",
                br#"
[package]
name = "foo"
version = "0.0.1"
"#,
            )
            .add_file("foo-0.0.1/README.md", b"readme")
            .build();

        let result = render_crate_file(serialized_archive).await.unwrap();
        assert!(result.contains("readme"))
    }

    #[tokio::test]
    async fn test_render_pkg_readme_w_link() {
        let serialized_archive = TarballBuilder::new()
            .add_file(
                "foo-0.0.1/Cargo.toml",
                br#"
[package]
name = "foo"
version = "0.0.1"
readme = "README.md"
repository = "https://github.com/foo/foo"
"#,
            )
            .add_file("foo-0.0.1/README.md", b"readme [link](./Other.md)")
            .build();

        let result = render_crate_file(serialized_archive).await.unwrap();
        assert!(result.contains("\"https://github.com/foo/foo/blob/HEAD/Other.md\""))
    }

    #[tokio::test]
    async fn test_render_pkg_readme_not_at_root() {
        let serialized_archive = TarballBuilder::new()
            .add_file(
                "foo-0.0.1/Cargo.toml",
                br#"
[package]
name = "foo"
version = "0.0.1"
readme = "docs/README.md"
repository = "https://github.com/foo/foo"
"#,
            )
            .add_file(
                "foo-0.0.1/docs/README.md",
                b"docs/readme [link](./Other.md)",
            )
            .build();

        let result = render_crate_file(serialized_archive).await.unwrap();
        assert!(result.contains("docs/readme"));
        assert!(result.contains("\"https://github.com/foo/foo/blob/HEAD/docs/Other.md\""))
    }

    /// Runs the command for a `foo-1.0.0` version with the given `notable_files`
    /// value and checks that a previously rendered README is kept.
    async fn render_with_notable_files(notable_files: Option<Value>) -> Summary {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        let manifest = b"[package]\nname = \"foo\"\nversion = \"1.0.0\"";
        let tarball = TarballBuilder::new()
            .add_file("foo-1.0.0/Cargo.toml", manifest)
            .add_file("foo-1.0.0/README.md", b"readme")
            .build();
        let storage = Arc::new(Storage::from_config(&StorageConfig::in_memory()));
        publish(&mut conn, &storage, "foo-1.0.0", tarball).await;

        let update = diesel::update(versions::table).set(versions::notable_files.eq(notable_files));
        assert_ok!(update.execute(&mut conn).await);

        let key = StorageKey::for_readme("foo", "1.0.0");
        assert_ok!(storage.upload(&key, "existing".into()).await);

        let summary = assert_ok!(render_readmes(&mut conn, storage.clone(), OPTS).await);
        assert_eq!(assert_ok!(storage.download(&key).await), "existing");
        summary
    }

    #[tokio::test]
    async fn skips_versions_without_notable_files() {
        let summary = render_with_notable_files(None).await;
        assert_compact_debug_snapshot!(summary, @"Summary { rendered: 0, empty: 0, no_readme: 0, missing_readme: 0, not_analyzed: 1, failed_analysis: 0, failed: 0 }");
    }

    #[tokio::test]
    async fn skips_versions_with_failed_analysis() {
        let summary = render_with_notable_files(Some(json!({ "status": "error" }))).await;
        assert_compact_debug_snapshot!(summary, @"Summary { rendered: 0, empty: 0, no_readme: 0, missing_readme: 0, not_analyzed: 0, failed_analysis: 1, failed: 0 }");
    }

    #[tokio::test]
    async fn skips_readme_outside_of_package() {
        let serialized_archive = TarballBuilder::new()
            .add_file(
                "foo-0.0.1/Cargo.toml",
                br#"
[package]
name = "foo"
version = "0.0.1"
readme = "../README.md"
"#,
            )
            .build();

        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;
        let storage = Arc::new(Storage::from_config(&StorageConfig::in_memory()));
        publish(&mut conn, &storage, "foo-0.0.1", serialized_archive).await;

        let summary = assert_ok!(render_readmes(&mut conn, storage, OPTS).await);
        assert_compact_debug_snapshot!(summary, @"Summary { rendered: 0, empty: 0, no_readme: 0, missing_readme: 1, not_analyzed: 0, failed_analysis: 0, failed: 0 }");
    }

    #[tokio::test]
    async fn test_render_pkg_implicit_readme_without_extension() {
        let serialized_archive = TarballBuilder::new()
            .add_file(
                "foo-0.0.1/Cargo.toml",
                br#"
[package]
name = "foo"
version = "0.0.1"
"#,
            )
            .add_file("foo-0.0.1/README", b"*readme*")
            .build();

        let result = render_crate_file(serialized_archive).await.unwrap();
        assert_eq!(result, "<p><em>readme</em></p>\n");
    }
}
