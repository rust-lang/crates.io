use crate::util::TestApp;
use crates_io::worker::jobs::trustpub::DeleteExpiredTokens;
use crates_io_database::models::trustpub::NewToken;
use crates_io_database::schema::trustpub_tokens;
use crates_io_worker::BackgroundJob;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use insta::assert_compact_debug_snapshot;
use jiff::{SignedDuration, Timestamp};

#[tokio::test(flavor = "multi_thread")]
async fn test_expiry() -> anyhow::Result<()> {
    let (app, _client) = TestApp::full().empty().await;
    let mut conn = app.db_conn().await;

    let token = NewToken {
        expires_at: Timestamp::now() + SignedDuration::from_mins(30),
        hashed_token: &[0xC0, 0xFF, 0xEE],
        crate_ids: &[1],
        trustpub_data: None,
    };
    token.insert(&conn).await?;

    let token = NewToken {
        expires_at: Timestamp::now() - SignedDuration::from_mins(5),
        hashed_token: &[0xBA, 0xAD, 0xF0, 0x0D],
        crate_ids: &[2],
        trustpub_data: None,
    };
    token.insert(&conn).await?;

    DeleteExpiredTokens.enqueue(&conn).await?;
    app.run_pending_background_jobs().await;

    // Check that the expired token was deleted
    let crate_ids: Vec<Vec<Option<i32>>> = trustpub_tokens::table
        .select(trustpub_tokens::crate_ids)
        .load(&mut conn)
        .await?;

    assert_compact_debug_snapshot!(crate_ids, @"[[Some(1)]]");

    Ok(())
}
