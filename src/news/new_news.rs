use crate::{schema::news, websites::WebsiteCategory};
use diesel::{Insertable, prelude::AsChangeset};

#[derive(Insertable, AsChangeset)]
#[diesel(table_name = news)]
pub struct NewNews {
    pub website_code: String,
    category: WebsiteCategory,
    created_at: Option<chrono::NaiveDateTime>,
    updated_at: Option<chrono::NaiveDateTime>,
    published_at: Option<chrono::NaiveDateTime>,
    image_url: Option<String>,
    pub title: String,
    content: String,
}

impl NewNews {
    pub fn new(
        website_code: &str,
        category: &WebsiteCategory,
        created_at: Option<chrono::NaiveDateTime>,
        updated_at: Option<chrono::NaiveDateTime>,
        published_at: Option<chrono::NaiveDateTime>,
        image_url: Option<String>,
        title: &str,
        content: &str,
    ) -> Self {
        Self {
            website_code: website_code.to_string(),
            category: category.to_owned(),
            created_at,
            updated_at,
            published_at,
            image_url,
            title: title.to_string(),
            content: content.to_string(),
        }
    }
}
