use crate::{schema::news, websites::WebsiteCategory};
use diesel::Insertable;

#[derive(Insertable)]
#[diesel(table_name = news)]
pub struct NewNews {
    website_code: String,
    category: WebsiteCategory,
    created_at: Option<chrono::NaiveDateTime>,
    updated_at: Option<chrono::NaiveDateTime>,
    published_at: Option<chrono::NaiveDateTime>,
    image_url: Option<String>,
    title: String,
    content: String,
}

impl NewNews {
    fn new(
        website_code: String,
        category: WebsiteCategory,
        created_at: Option<chrono::NaiveDateTime>,
        updated_at: Option<chrono::NaiveDateTime>,
        published_at: Option<chrono::NaiveDateTime>,
        image_url: Option<String>,
        title: String,
        content: String,
    ) -> Self {
        Self {
            website_code,
            category,
            created_at,
            updated_at,
            published_at,
            image_url,
            title,
            content,
        }
    }
}
