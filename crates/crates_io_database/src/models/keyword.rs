use diesel::prelude::*;
use diesel::sql_types::Integer;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use jiff::Timestamp;

use crate::fns::lower;
use crate::models::Crate;
use crate::schema::*;

#[derive(Clone, Identifiable, HasQuery, Debug)]
pub struct Keyword {
    pub id: i32,
    pub keyword: String,
    pub crates_cnt: i32,
    pub created_at: Timestamp,
}

#[derive(Associations, Insertable, Identifiable, Debug, Clone, Copy)]
#[diesel(
    table_name = crates_keywords,
    check_for_backend(diesel::pg::Pg),
    primary_key(crate_id, keyword_id),
    belongs_to(Keyword),
    belongs_to(Crate),
)]
pub struct CrateKeyword {
    crate_id: i32,
    keyword_id: i32,
}

impl Keyword {
    pub async fn find_by_keyword(mut conn: &AsyncPgConnection, name: &str) -> QueryResult<Keyword> {
        Keyword::query()
            .filter(keywords::keyword.eq(lower(name)))
            .first(&mut conn)
            .await
    }

    pub async fn find_or_create_all(
        mut conn: &AsyncPgConnection,
        names: &[&str],
    ) -> QueryResult<Vec<Keyword>> {
        let lowercase_names: Vec<_> = names.iter().map(|s| s.to_lowercase()).collect();

        let new_keywords: Vec<_> = lowercase_names
            .iter()
            .map(|s| keywords::keyword.eq(s))
            .collect();

        diesel::insert_into(keywords::table)
            .values(&new_keywords)
            .on_conflict_do_nothing()
            .execute(&mut conn)
            .await?;

        Keyword::query()
            .filter(keywords::keyword.eq_any(&lowercase_names))
            .load(&mut conn)
            .await
    }

    pub fn valid_name(name: &str) -> bool {
        let mut chars = name.chars();
        let first = match chars.next() {
            None => return false,
            Some(c) => c,
        };
        first.is_ascii_alphanumeric()
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '+')
    }

    pub async fn update_crate(
        conn: &mut AsyncPgConnection,
        crate_id: i32,
        keywords: &[&str],
    ) -> QueryResult<()> {
        conn.transaction(async |conn| {
            let keywords = Keyword::find_or_create_all(conn, keywords).await?;

            let ids: Vec<_> = keywords.iter().map(|kw| kw.id).collect();
            let current = crates_keywords::table.filter(crates_keywords::crate_id.eq(crate_id));

            diesel::delete(current.filter(crates_keywords::keyword_id.ne_all(&ids)))
                .execute(conn)
                .await?;

            let missing = keywords::table
                .filter(keywords::id.eq_any(ids))
                .filter(keywords::id.ne_all(current.select(crates_keywords::keyword_id)))
                .select((crate_id.into_sql::<Integer>(), keywords::id));

            diesel::insert_into(crates_keywords::table)
                .values(missing)
                .into_columns((crates_keywords::crate_id, crates_keywords::keyword_id))
                .execute(conn)
                .await?;

            Ok(())
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crates_io_test_db::TestDatabase;

    #[tokio::test]
    #[allow(clippy::iter_next_slice)]
    async fn dont_associate_with_non_lowercased_keywords() {
        let test_db = TestDatabase::new();
        let mut conn = test_db.async_connect().await;

        // The code should be preventing lowercased keywords from existing,
        // but if one happens to sneak in there, don't associate crates with it.

        diesel::insert_into(keywords::table)
            .values(keywords::keyword.eq("NO"))
            .execute(&mut conn)
            .await
            .unwrap();

        let associated = Keyword::find_or_create_all(&conn, &["no"]).await.unwrap();
        assert_eq!(associated.len(), 1);
        assert_eq!(associated.iter().next().unwrap().keyword, "no");
    }
}
