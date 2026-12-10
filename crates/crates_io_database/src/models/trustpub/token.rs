use crate::models::TrustpubData;
use crate::schema::trustpub_tokens;
use diesel::prelude::*;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use jiff::Timestamp;

#[derive(Debug, Insertable)]
#[diesel(table_name = trustpub_tokens, check_for_backend(diesel::pg::Pg))]
pub struct NewToken<'a> {
    pub expires_at: Timestamp,
    pub hashed_token: &'a [u8],
    pub crate_ids: &'a [i32],
    pub trustpub_data: Option<&'a TrustpubData>,
}

impl NewToken<'_> {
    pub async fn insert(&self, mut conn: &AsyncPgConnection) -> QueryResult<()> {
        self.insert_into(trustpub_tokens::table)
            .execute(&mut conn)
            .await?;

        Ok(())
    }
}
