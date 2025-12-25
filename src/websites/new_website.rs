use crate::{schema::websites, websites::website_category::WebsiteCategory};
use diesel::Insertable;

#[derive(Insertable)]
#[diesel(table_name = websites)]
pub(super) struct NewWebsite {
    pub code: String,
    category: WebsiteCategory,
    url: String,
    name: String,
    description: Option<String>,
}

impl NewWebsite {
    fn new(
        code: String,
        category: WebsiteCategory,
        url: String,
        name: String,
        description: String,
    ) -> Self {
        Self {
            code,
            category,
            url,
            name,
            description: Some(description),
        }
    }

    pub(super) fn prepare_seeds() -> Vec<Self> {
        let mut seeds = Vec::new();

        let indo_gov_url = std::env::var("INDO_GOV_API_URL").expect("INDO_GOV_API_URL must be set");
        seeds.push(Self::new(
            "IND_GO_ID".to_string(),
            WebsiteCategory::Government,
            indo_gov_url,
            "INDONESIA GO ID".to_string(),
            "https://indonesia.go.id".to_string(),
        ));
        seeds
    }
}
