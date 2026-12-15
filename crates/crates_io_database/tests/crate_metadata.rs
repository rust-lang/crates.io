use crates_io_database::models::{Category, Keyword};
use crates_io_database::schema::{categories, crates};
use crates_io_test_db::TestDatabase;
use diesel::prelude::*;
use diesel_async::{AsyncConnection, RunQueryDsl};

/// Checks that unchanged metadata leaves both counters available to other publishers.
#[tokio::test]
async fn unchanged_metadata_does_not_lock_counters() -> QueryResult<()> {
    let db = TestDatabase::new();
    let mut conn = db.async_connect().await;
    let id = diesel::insert_into(crates::table)
        .values(crates::name.eq("example"))
        .returning(crates::id)
        .get_result(&mut conn)
        .await?;
    diesel::insert_into(categories::table)
        .values((categories::category.eq("CLI"), categories::slug.eq("cli")))
        .execute(&mut conn)
        .await?;
    Category::update_crate(&mut conn, id, &["cli"]).await?;
    Keyword::update_crate(&mut conn, id, &["cli"]).await?;

    let mut other = db.async_connect().await;
    conn.transaction(async |conn| {
        Category::update_crate(conn, id, &["cli"]).await?;
        Keyword::update_crate(conn, id, &["cli"]).await?;

        // NOWAIT fails immediately if an association trigger locked either row.
        let category = Category::query().for_update().no_wait();
        let keyword = Keyword::query().for_update().no_wait();
        category.first(&mut other).await?;
        keyword.first(&mut other).await?;
        Ok(())
    })
    .await
}
