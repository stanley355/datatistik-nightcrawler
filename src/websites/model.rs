use diesel::{
    ExpressionMethods, PgConnection, QueryDsl, QueryResult, Queryable, RunQueryDsl, Selectable,
    SelectableHelper,
};

use super::website_category::WebsiteCategory;
use crate::schema;
use crate::websites::new_website::NewWebsite;

#[allow(unused)]
#[derive(Debug, Queryable, Selectable)]
#[diesel(table_name = crate::schema::websites)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Website {
    id: uuid::Uuid,
    created_at: chrono::NaiveDateTime,
    updated_at: chrono::NaiveDateTime,
    pub code: String,
    pub category: WebsiteCategory,
    pub url: String,
    name: String,
    description: Option<String>,
}

impl Website {
    pub fn find(connection: &mut PgConnection, code: &str) -> QueryResult<Website> {
        schema::websites::table
            .filter(schema::websites::dsl::code.eq(code))
            .get_result(connection)
    }

    pub fn find_all(connection: &mut PgConnection) -> QueryResult<Vec<Website>> {
        schema::websites::table.get_results(connection)
    }

    pub fn create(connection: &mut PgConnection, new_website: &NewWebsite) -> QueryResult<Website> {
        diesel::insert_into(crate::schema::websites::table)
            .values(new_website)
            .returning(Website::as_returning())
            .get_result(connection)
    }

    pub fn run_seed(connection: &mut PgConnection) {
        let seeds: Vec<NewWebsite> = NewWebsite::prepare_seeds();

        for seed in seeds {
            match Self::find(connection, &seed.code) {
                Ok(previous) => dbg!("Skipped creating website with code {}", previous.code),
                Err(_) => match Self::create(connection, &seed) {
                    Ok(created) => dbg!("Created new website with code {}", created.code),
                    Err(_) => {
                        dbg!("Error creating website with code {}:", seed.code.clone())
                    }
                },
            };
        }

        dbg!("Seeding completed");
    }
}
