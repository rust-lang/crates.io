use crates_io_database::models::{Category, Keyword};
use crates_io_database::schema::{categories, crates, keywords};
use crates_io_test_db::TestDatabase;
use diesel::prelude::*;
use diesel_async::{AsyncConnection, RunQueryDsl};

/// Checks that retained metadata leaves its counters available to other publishers.
#[tokio::test]
async fn retained_metadata_does_not_lock_counters() -> QueryResult<()> {
    let db = TestDatabase::new();
    let mut conn = db.async_connect().await;
    let id = diesel::insert_into(crates::table)
        .values(crates::name.eq("example"))
        .returning(crates::id)
        .get_result(&mut conn)
        .await?;
    let new_category = |slug| (categories::category.eq(slug), categories::slug.eq(slug));
    diesel::insert_into(categories::table)
        .values(["a", "b", "c", "d"].map(new_category))
        .execute(&mut conn)
        .await?;
    Category::update_crate(&mut conn, id, &["a", "b", "c"]).await?;
    Keyword::update_crate(&mut conn, id, &["a", "b", "c"]).await?;

    let mut other = db.async_connect().await;
    conn.transaction(async |conn| {
        Category::update_crate(conn, id, &["b", "c", "d"]).await?;
        Keyword::update_crate(conn, id, &["b", "c", "d"]).await?;

        // `b` and `c` were kept, so their counters must not be locked.
        // NOWAIT fails immediately if they are.
        let kept = Category::query().filter(categories::slug.eq_any(["b", "c"]));
        kept.for_update().no_wait().load(&mut other).await?;
        let kept = Keyword::query().filter(keywords::keyword.eq_any(["b", "c"]));
        kept.for_update().no_wait().load(&mut other).await?;
        QueryResult::Ok(())
    })
    .await?;

    let expected = [("a", 0), ("b", 1), ("c", 1), ("d", 1)].map(|(s, n)| (s.to_string(), n));

    let query = categories::table.select((categories::slug, categories::crates_cnt));
    let counts: Vec<(String, i32)> = query.order(categories::slug).load(&mut conn).await?;
    assert_eq!(counts, expected);

    let query = keywords::table.select((keywords::keyword, keywords::crates_cnt));
    let counts: Vec<(String, i32)> = query.order(keywords::keyword).load(&mut conn).await?;
    assert_eq!(counts, expected);

    Ok(())
}
