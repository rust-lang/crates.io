use crate::util::TestApp;
use crates_io::worker::jobs::trustpub::DeleteExpiredJtis;
use crates_io_database::models::trustpub::NewUsedJti;
use crates_io_database::schema::trustpub_used_jtis;
use crates_io_worker::BackgroundJob;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use insta::assert_compact_debug_snapshot;
use jiff::{SignedDuration, Timestamp};

#[tokio::test(flavor = "multi_thread")]
async fn test_expiry() -> anyhow::Result<()> {
    let (app, _client) = TestApp::full().empty().await;
    let mut conn = app.db_conn().await;

    let jti = NewUsedJti {
        expires_at: Timestamp::now() + SignedDuration::from_mins(30),
        jti: "foo",
    };
    jti.insert(&conn).await?;

    let jti = NewUsedJti {
        expires_at: Timestamp::now() - SignedDuration::from_mins(5),
        jti: "bar",
    };
    jti.insert(&conn).await?;

    DeleteExpiredJtis.enqueue(&conn).await?;
    app.run_pending_background_jobs().await;

    // Check that the expired token was deleted
    let known_jtis: Vec<String> = trustpub_used_jtis::table
        .select(trustpub_used_jtis::jti)
        .load(&mut conn)
        .await?;

    assert_compact_debug_snapshot!(known_jtis, @r#"["foo"]"#);

    Ok(())
}
