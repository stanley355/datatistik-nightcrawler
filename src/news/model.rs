use diesel::{
    ExpressionMethods, PgConnection, QueryDsl, QueryResult, Queryable, RunQueryDsl, Selectable,
    SelectableHelper,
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
    published_at: chrono::NaiveDateTime,
    pub slug: String,
    image_url: Option<String>,
    pub title: String,
    content: String,
    seo_title: Option<String>,
    seo_description: Option<String>,
    is_headline: bool,
}

impl News {
    pub fn find(connection: &mut PgConnection, slug: &str) -> QueryResult<News> {
        schema::news::table
            .filter(schema::news::dsl::slug.eq(slug))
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
        match Self::find(connection, &new_news.slug) {
            Ok(old_news) => Self::update(connection, &old_news.id, new_news),
            Err(_) => Self::create(connection, new_news),
        }
    }
}
