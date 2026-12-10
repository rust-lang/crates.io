use std::collections::BTreeSet;

use crate::worker::WorkerContext;
use anyhow::Context;
use crates_io_database::models::CloudFrontDistribution;
use crates_io_worker::BackgroundJob;
use futures_util::TryStreamExt;
use jiff::civil::Date;
use object_store::{ObjectMeta, ObjectStore, ObjectStoreExt};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

const INDEX_PATH: &str = "archive/version-downloads/index.html";
const INDEX_JSON_PATH: &str = "archive/version-downloads/index.json";

/// Generates `index.html` and `index.json` for the version download CSVs exported to S3.
#[derive(Serialize, Deserialize, Default)]
pub struct IndexVersionDownloadsArchive;

impl BackgroundJob for IndexVersionDownloadsArchive {
    const JOB_NAME: &'static str = "index_version_downloads_archive";
    const DEDUPLICATED: bool = true;

    type Context = WorkerContext;

    async fn run(self, ctx: Self::Context) -> anyhow::Result<()> {
        info!("Indexing old version downloads…");

        let Some(downloads_archive_store) = ctx.downloads_archive_store.as_ref() else {
            warn!("No downloads archive store configured");
            return Ok(());
        };

        info!("Gathering CSV files from object store…");
        let files = match FileSet::new_from_store(downloads_archive_store).await {
            Ok(files) => files,
            Err(error) => {
                warn!("Error generating index.html: {error}");
                return Err(error);
            }
        };
        info!("{} files found", files.0.len());

        info!("Generating and uploading index.html…");
        if let Err(error) = generate_html(downloads_archive_store, &files).await {
            warn!("Error generating index.html: {error}");
            return Err(error);
        };
        info!("index.html generated and uploaded");

        info!("Generating and uploading index.json…");
        if let Err(error) = generate_json(downloads_archive_store, &files).await {
            warn!("Error generating index.json: {error}");
            return Err(error);
        }
        info!("index.json generated and uploaded");

        info!("Invalidating CDN caches…");
        let conn = ctx.deadpool.get().await?;
        let dist = CloudFrontDistribution::Static;

        let result = ctx.invalidate_cdns(&conn, dist, INDEX_PATH).await;
        if let Err(error) = result {
            warn!("Failed to invalidate CDN caches: {error:#}");
        }

        let result = ctx.invalidate_cdns(&conn, dist, INDEX_JSON_PATH);
        if let Err(error) = result.await {
            warn!("Failed to invalidate CDN caches: {error:#}");
        }

        info!("CDN caches invalidated");

        info!("Finished indexing old version downloads");
        Ok(())
    }
}

/// Generates and uploads an index.html based on the objects within the given store.
async fn generate_html(store: &impl ObjectStore, files: &FileSet) -> anyhow::Result<()> {
    let index = files.to_html().context("rendering template")?;

    store
        .put(&"index.html".into(), index.into())
        .await
        .context("uploading index.html")?;

    Ok(())
}

/// Generates and uploads an index.json based on the objects within the given store.
async fn generate_json(store: &impl ObjectStore, files: &FileSet) -> anyhow::Result<()> {
    let content = serde_json::to_string(files)?;

    store
        .put(&"index.json".into(), content.into())
        .await
        .context("uploading index.json")?;

    Ok(())
}

#[derive(Serialize, Debug, Default)]
struct FileSet(BTreeSet<File>);

impl FileSet {
    async fn new_from_store(store: &impl ObjectStore) -> anyhow::Result<Self> {
        let mut set = BTreeSet::new();
        let mut contents = store.list(None);
        while let Some(object) = contents.try_next().await? {
            match File::try_from(object) {
                Ok(file) => {
                    set.insert(file);
                }
                Err(e) => {
                    warn!(?e, "ignoring file in object store");
                }
            }
        }

        Ok(Self(set))
    }

    pub fn to_html(&self) -> anyhow::Result<String> {
        use minijinja::{Environment, context, value::Serde};

        let template = include_str!("index.html.j2");
        let context = context! {
            page => Serde(IndexPage::new(self)),
        };

        let mut env = Environment::new();
        env.add_filter("filesize", format_size);
        Ok(env.render_str(template, context)?)
    }
}

/// Template context for `index.html`, with the files grouped by year and month, newest first.
#[derive(Serialize)]
struct IndexPage<'a> {
    latest: Option<&'a File>,
    first_date: Option<Date>,
    years: Vec<YearGroup<'a>>,
}

/// The archived files of one calendar year.
#[derive(Serialize)]
struct YearGroup<'a> {
    year: i16,
    /// Total size of all files of the year in bytes.
    size: u64,
    months: Vec<MonthGroup<'a>>,
}

/// The archived files of one calendar month.
#[derive(Serialize)]
struct MonthGroup<'a> {
    /// Month name and year, like `September 2026`.
    name: String,
    files: Vec<&'a File>,
}

impl<'a> IndexPage<'a> {
    fn new(file_set: &'a FileSet) -> Self {
        let files: Vec<&File> = file_set.0.iter().collect();

        let years = files
            .chunk_by(|a, b| a.date.year() == b.date.year())
            .map(|year_files| YearGroup {
                year: year_files[0].date.year(),
                size: year_files.iter().map(|file| file.size).sum(),
                months: year_files
                    .chunk_by(|a, b| a.date.month() == b.date.month())
                    .map(|month_files| MonthGroup {
                        name: month_files[0].date.strftime("%B %Y").to_string(),
                        files: month_files.to_vec(),
                    })
                    .collect(),
            })
            .collect();

        Self {
            latest: files.first().copied(),
            first_date: files.last().map(|file| file.date),
            years,
        }
    }
}

/// Formats a byte count with decimal units, like `4.1 MB`.
fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];

    if bytes < 1000 {
        return format!("{bytes} B");
    }

    let mut size = bytes as f64 / 1000.;
    let mut unit = UNITS[0];
    for next_unit in &UNITS[1..] {
        if size < 1000. {
            break;
        }
        size /= 1000.;
        unit = next_unit;
    }

    format!("{size:.1} {unit}")
}

#[derive(Serialize, Debug, Eq)]
struct File {
    name: String,
    size: u64,
    /// The day whose downloads the file contains, parsed from its name.
    #[serde(skip)]
    date: Date,
}

impl Ord for File {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // This is intentionally reversed so that the most recent file appears at the top of the
        // index.
        other.name.cmp(&self.name)
    }
}

impl PartialEq for File {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl PartialOrd for File {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl TryFrom<ObjectMeta> for File {
    type Error = anyhow::Error;

    fn try_from(object: ObjectMeta) -> Result<Self, Self::Error> {
        match object.location.filename() {
            Some(filename) if filename.ends_with(".csv") => {
                let stem = filename.trim_end_matches(".csv");
                let date = Date::strptime("%Y-%m-%d", stem).with_context(|| {
                    format!("ignoring CSV file without a date name: {filename}")
                })?;

                Ok(Self {
                    name: filename.to_string(),
                    size: object.size,
                    date,
                })
            }
            Some(filename) => Err(anyhow::anyhow!("ignoring non-CSV file: {filename}")),
            None => Err(anyhow::anyhow!(
                "cannot get filename for object: {object:?}"
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use googletest::prelude::*;
    use insta::assert_snapshot;
    use object_store::memory::InMemory;

    use super::*;

    #[test]
    fn test_format_size() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(999), "999 B");
        assert_eq!(format_size(1_000), "1.0 KB");
        assert_eq!(format_size(45_200), "45.2 KB");
        assert_eq!(format_size(4_132_447), "4.1 MB");
        assert_eq!(format_size(3_612_345_678), "3.6 GB");
        assert_eq!(format_size(1_234_567_890_123), "1.2 TB");
    }

    #[tokio::test]
    async fn test_generate_html() -> anyhow::Result<()> {
        let store = fake_store().await?;
        let files = FileSet::new_from_store(&store).await?;
        generate_html(&store, &files).await?;

        let index = store.get(&"index.html".into()).await?.bytes().await?;

        // This should have overwritten the previous file of just null bytes.
        assert_that!(index.iter().any(|b| *b != b'\0'), eq(true));

        assert_snapshot!(std::str::from_utf8(&index)?);

        Ok(())
    }

    #[tokio::test]
    async fn test_generate_html_empty() -> anyhow::Result<()> {
        let store = InMemory::new();
        let files = FileSet::new_from_store(&store).await?;
        generate_html(&store, &files).await?;

        let index = store.get(&"index.html".into()).await?.bytes().await?;
        assert_snapshot!(std::str::from_utf8(&index)?);

        Ok(())
    }

    #[tokio::test]
    async fn test_generate_json() -> anyhow::Result<()> {
        let store = fake_store().await?;
        let files = FileSet::new_from_store(&store).await?;
        generate_json(&store, &files).await?;

        let index = store.get(&"index.json".into()).await?.bytes().await?;
        assert_snapshot!(std::str::from_utf8(&index)?);

        Ok(())
    }

    #[tokio::test]
    async fn test_generate_json_empty() -> anyhow::Result<()> {
        let store = fake_store().await?;
        let files = FileSet::new_from_store(&store).await?;
        generate_json(&store, &files).await?;

        let index = store.get(&"index.json".into()).await?.bytes().await?;
        assert_snapshot!(std::str::from_utf8(&index)?);

        Ok(())
    }

    #[tokio::test]
    async fn test_template_context() -> anyhow::Result<()> {
        let store = fake_store().await?;
        let files = FileSet::new_from_store(&store).await?;

        // Validate that only the expected date CSVs are present, in order.
        let filenames: Vec<_> = files.0.iter().map(|file| file.name.as_str()).collect();

        assert_that!(
            filenames,
            container_eq([
                "2024-08-01.csv",
                "2024-07-31.csv",
                "2024-07-30.csv",
                "2024-07-29.csv",
                "2023-12-31.csv"
            ]),
        );

        assert_snapshot!(files.to_html()?);

        Ok(())
    }

    async fn fake_store() -> anyhow::Result<InMemory> {
        let store = InMemory::new();

        for (name, size) in [
            // Firstly, here are some plausible fake entries in random order.
            ("2024-07-31.csv", 123),
            ("2024-07-30.csv", 124),
            ("2024-08-01.csv", 138),
            ("2024-07-29.csv", 234),
            ("2023-12-31.csv", 1500),
            // A CSV file whose name is not a date.
            ("notes.csv", 10),
            // Now for the junk that we want to ignore. Let's put in an index.
            ("index.html", 40),
            // And a nested file that isn't CSV at all.
            ("foo/bar", 50),
        ] {
            store.put(&name.into(), vec![0u8; size].into()).await?;
        }

        Ok(store)
    }
}
