use diesel::{
    BoolExpressionMethods, ExpressionMethods, PgConnection, QueryDsl, QueryResult, Queryable,
    RunQueryDsl, Selectable,
};

use crate::schema;
use crate::websites::WebsiteCategory;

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
    title: String,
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

    // pub fn create(connection: &mut PgConnection, new_website: &NewWebsite) -> QueryResult<Website> {
    //     diesel::insert_into(crate::schema::websites::table)
    //         .values(new_website)
    //         .returning(Website::as_returning())
    //         .get_result(connection)
    // }
}
