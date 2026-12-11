use crate::schema::crates;
use crate::storage::StorageKey;
use crate::worker::WorkerContext;
use crates_io_worker::BackgroundJob;
use diesel::prelude::*;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Serialize, Deserialize)]
pub struct SyncCratesFeed;

/// Items younger than this will always be included in the feed.
const ALWAYS_INCLUDE_AGE: SignedDuration = SignedDuration::from_mins(60);

/// The number of items to include in the feed.
///
/// If there are less than this number of items in the database, the feed will
/// contain fewer items. If there are more items in the database that are
/// younger than [`ALWAYS_INCLUDE_AGE`], all of them will be included in
/// the feed.
const NUM_ITEMS: i64 = 50;

impl BackgroundJob for SyncCratesFeed {
    const JOB_NAME: &'static str = "sync_crates_feed";
    const DEDUPLICATED: bool = true;

    type Context = WorkerContext;

    async fn run(self, ctx: Self::Context) -> anyhow::Result<()> {
        let key = StorageKey::CratesFeed;
        let domain = &ctx.config.domain_name;

        info!("Loading latest {NUM_ITEMS} crates from the database…");
        let conn = ctx.deadpool.get().await?;
        let new_crates = load_new_crates(&conn).await?;

        let items = new_crates
            .into_iter()
            .map(|c| c.into_rss_item(domain))
            .collect::<Result<_, _>>()?;

        let channel = rss::Channel {
            title: "crates.io: newest crates".to_string(),
            link: format!("https://{domain}/"),
            description: "Newest crates registered on the crates.io package registry".to_string(),
            items,
            ..super::channel_defaults(ctx.storage.location(&key))
        };

        super::publish_channel(&ctx, &conn, &key, &channel).await?;

        info!("Finished syncing crates feed");
        Ok(())
    }
}

/// Load the latest crates from the database.
///
/// This function will load all crates from the database that are younger
/// than [`ALWAYS_INCLUDE_AGE`]. If there are less than [`NUM_ITEMS`] crates
/// then the list will be padded with older crates until [`NUM_ITEMS`] are
/// returned.
async fn load_new_crates(mut conn: &AsyncPgConnection) -> QueryResult<Vec<NewCrate>> {
    let threshold_dt = Timestamp::now() - ALWAYS_INCLUDE_AGE;

    let new_crates = NewCrate::query()
        .filter(crates::created_at.gt(threshold_dt))
        .order(crates::created_at.desc())
        .load(&mut conn)
        .await?;

    let num_new_crates = new_crates.len();
    if num_new_crates as i64 >= NUM_ITEMS {
        return Ok(new_crates);
    }

    NewCrate::query()
        .order(crates::created_at.desc())
        .limit(NUM_ITEMS)
        .load(&mut conn)
        .await
}

#[derive(Debug, HasQuery)]
#[diesel(table_name = crates)]
struct NewCrate {
    #[diesel(select_expression = crates::columns::name)]
    name: String,
    #[diesel(select_expression = crates::columns::description)]
    description: Option<String>,
    #[diesel(select_expression = crates::columns::created_at)]
    time: Timestamp,
}

impl NewCrate {
    fn into_rss_item(self, domain: &str) -> Result<rss::Item, jiff::Error> {
        let title = format!("New crate created: {}", self.name);
        let link = format!("https://{domain}/crates/{}", self.name);
        let pub_date = super::pub_date(self.time)?;

        let guid = rss::Guid {
            value: link.clone(),
            permalink: true,
        };

        Ok(rss::Item {
            guid: Some(guid),
            title: Some(title),
            link: Some(link),
            description: self.description,
            pub_date: Some(pub_date),
            extensions: super::crates_extensions([("name", self.name)]),
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;
    use crates_io_test_db::TestDatabase;
    use diesel_async::AsyncPgConnection;
    use futures_util::future::join_all;
    use insta::assert_debug_snapshot;
    use std::borrow::Cow;
    use std::future::Future;

    #[tokio::test]
    async fn test_load_version_updates() {
        crate::util::tracing::init_for_test();

        let db = TestDatabase::new();
        let conn = db.async_connect().await;

        const DAY: SignedDuration = SignedDuration::from_hours(24);
        let now = Timestamp::now();

        let new_crates = assert_ok!(load_new_crates(&conn).await);
        assert_eq!(new_crates.len(), 0);

        // If there are less than NUM_ITEMS crates, they should all be returned
        let futures = [
            create_crate(&conn, "foo", now - DAY * 123),
            create_crate(&conn, "bar", now - DAY * 110),
            create_crate(&conn, "baz", now - DAY * 100),
            create_crate(&conn, "qux", now - DAY * 90),
        ];
        join_all(futures).await;

        let new_crates = assert_ok!(load_new_crates(&conn).await);
        assert_eq!(new_crates.len(), 4);
        assert_debug_snapshot!(new_crates.iter().map(|u| &u.name).collect::<Vec<_>>());

        // If there are more than NUM_ITEMS crates, only the most recent NUM_ITEMS should be returned
        let mut futures = Vec::new();
        for i in 1..=NUM_ITEMS {
            let name = format!("crate-{i}");
            let publish_time = now - DAY * 90 + SignedDuration::from_hours(i);
            futures.push(create_crate(&conn, name, publish_time));
        }
        join_all(futures).await;

        let new_crates = assert_ok!(load_new_crates(&conn).await);
        assert_eq!(new_crates.len() as i64, NUM_ITEMS);
        assert_debug_snapshot!(new_crates.iter().map(|u| &u.name).collect::<Vec<_>>());

        // But if there are more than NUM_ITEMS crates that are younger than ALWAYS_INCLUDE_AGE, all of them should be returned
        let mut futures = Vec::new();
        for i in 1..=(NUM_ITEMS + 10) {
            let name = format!("other-crate-{i}");
            let publish_time = now - SignedDuration::from_mins(30) + SignedDuration::from_secs(i);
            futures.push(create_crate(&conn, name, publish_time));
        }
        join_all(futures).await;

        let new_crates = assert_ok!(load_new_crates(&conn).await);
        assert_eq!(new_crates.len() as i64, NUM_ITEMS + 10);
        assert_debug_snapshot!(new_crates.iter().map(|u| &u.name).collect::<Vec<_>>());
    }

    fn create_crate<T: Into<Cow<'static, str>>>(
        mut conn: &AsyncPgConnection,
        name: T,
        publish_time: Timestamp,
    ) -> impl Future<Output = i32> + use<'_, T> {
        let future = diesel::insert_into(crates::table)
            .values((
                crates::name.eq(name.into()),
                crates::created_at.eq(publish_time),
                crates::updated_at.eq(publish_time),
            ))
            .returning(crates::id)
            .get_result(&mut conn);

        async move { future.await.unwrap() }
    }
}
