use diesel::{
    BoolExpressionMethods, ExpressionMethods, PgConnection, QueryDsl, QueryResult, Queryable,
    RunQueryDsl, Selectable, SelectableHelper,
};

use crate::news::NewNews;
use crate::schema;
use crate::websites::WebsiteCategory;

#[allow(unused)]
#[derive(Debug, Queryable, Selectable)]
#[diesel(table_name = crate::schema::news)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct News {
    id: uuid::Uuid,
    website_code: String,
    category: WebsiteCategory,
    created_at: chrono::NaiveDateTime,
    updated_at: chrono::NaiveDateTime,
    published_at: Option<chrono::NaiveDateTime>,
    image_url: Option<String>,
    pub title: String,
    content: String,
}

impl News {
    pub fn find(
        connection: &mut PgConnection,
        website_code: &str,
        title: &str,
    ) -> QueryResult<News> {
        schema::news::table
            .filter(
                schema::news::dsl::website_code
                    .eq(website_code)
                    .and(schema::news::dsl::title.eq(title)),
            )
            .get_result(connection)
    }

    fn create(connection: &mut PgConnection, new_news: &NewNews) -> QueryResult<News> {
        diesel::insert_into(crate::schema::news::table)
            .values(new_news)
            .returning(News::as_returning())
            .get_result(connection)
    }

    fn update(
        connection: &mut PgConnection,
        id: &uuid::Uuid,
        new_news: &NewNews,
    ) -> QueryResult<News> {
        diesel::update(crate::schema::news::table.filter(schema::news::dsl::id.eq(id)))
            .set(new_news)
            .returning(News::as_returning())
            .get_result(connection)
    }

    pub fn create_or_update(
        connection: &mut PgConnection,
        new_news: &NewNews,
    ) -> QueryResult<News> {
        match Self::find(connection, &new_news.website_code, &new_news.title) {
            Ok(old_news) => Self::update(connection, &old_news.id, new_news),
            Err(_) => Self::create(connection, new_news),
        }
    }
}
