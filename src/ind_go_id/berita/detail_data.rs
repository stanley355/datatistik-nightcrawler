use crate::{endpoint::Endpoint, news::NewNews, websites::WebsiteCategory};
use chrono::NaiveDateTime;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ContentMedia {
    content_media_file: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DetailData {
    post_title: String,
    post_content: String,
    created_date: String,
    last_edit: String,
    published_date: String,
    content_media: ContentMedia,
}

impl DetailData {
    pub(super) async fn new(url: &str, permalink: &str) -> Result<Self, reqwest::Error> {
        let path = format!("/api/berita/detail-data/{}", permalink);
        Endpoint::new(url, &path).get().await
    }

    pub fn to_news(self, url: &str, code: &str, category: &WebsiteCategory) -> NewNews {
        let created_at = NaiveDateTime::parse_from_str(&self.created_date, "%Y-%m-%dT%H:%M:%SZ")
            .expect("Fail to parse created_date");
        let updated_at = NaiveDateTime::parse_from_str(&self.last_edit, "%Y-%m-%dT%H:%M:%SZ")
            .expect("Fail to parse last_edit");
        let published_at =
            NaiveDateTime::parse_from_str(&self.published_date, "%Y-%m-%dT%H:%M:%SZ")
                .expect("Fail to parse published_date");
        let image_url = format!("{}/{}", url, self.content_media.content_media_file);
        NewNews::new(
            code,
            category,
            Some(created_at),
            Some(updated_at),
            Some(published_at),
            Some(image_url),
            &self.post_title,
            &self.post_content,
        )
    }
}
