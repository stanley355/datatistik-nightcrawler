use crate::{endpoint::Endpoint, news::NewNews, websites::WebsiteCategory};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Cover {
    path: String,
}

#[derive(Debug, Deserialize)]
pub struct Data {
    title: String,
    slug: String,
    content_html: String,
    published_at: String,
    created_at: String,
    updated_at: String,
    summary: String,
    cover: Cover,
}

impl Data {
    pub fn to_news(self, website_code: &str, category: &WebsiteCategory) -> NewNews {
        // The format string:
        // %A  - Full weekday name (Tuesday)
        // %e  - Day of the month, space-padded (23)
        // %B  - Full month name (December)
        // %Y  - Four-digit year (2025)
        // %R  - 24-hour time (17:40)
        let format = "%Y-%m-%dT%H:%M:%S%.6fZ";
        let created_at = chrono::NaiveDateTime::parse_from_str(&self.created_at, format)
            .expect("Fail to parse created_at");
        let updated_at = chrono::NaiveDateTime::parse_from_str(&self.updated_at, format)
            .expect("Fail to parse updated_at");
        let published_at = chrono::NaiveDateTime::parse_from_str(&self.published_at, format)
            .expect("Fail to parse published_at");
        NewNews::new(
            website_code,
            category,
            Some(created_at),
            Some(updated_at),
            Some(published_at),
            Some(self.cover.path),
            &self.title,
            &self.content_html,
            &self.slug,
            Some(self.title.clone()),
            Some(self.summary),
            false,
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct Article {
    pub data: Data,
}

impl Article {
    pub async fn crawl(
        url: &str,
        slug: &str,
        website_code: &str,
        category: &WebsiteCategory,
    ) -> Result<NewNews, reqwest::Error> {
        let path = format!("/api/v1/articles/{}", slug);
        match Endpoint::new(url, &path).get::<Self>().await {
            Ok(response) => Ok(response.data.to_news(website_code, category)),
            Err(err) => Err(err),
        }
    }
}
