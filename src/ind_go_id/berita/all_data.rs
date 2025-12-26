use super::detail_data::DetailData;
use crate::{endpoint::Endpoint, news::NewNews, websites::WebsiteCategory};
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
struct Body {
    paginate: bool,
    page_size: u32,
    page: u32,
    order_field: String,
    order_direction: String,
    search_keyword: Option<String>,
    post_category: u32,
}

#[derive(Debug, Deserialize)]
pub struct ContentMedia {
    content_media_file: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Results {
    post_title: String,
    post_content: String,
    created_date: String,
    last_edit: String,
    published_date: String,
    content_media: Vec<ContentMedia>,
}

impl Results {
    pub fn to_news(self, url: &str, code: &str, category: &WebsiteCategory) -> NewNews {
        let created_at = NaiveDateTime::parse_from_str(&self.created_date, "%Y-%m-%dT%H:%M:%SZ")
            .expect("Fail to parse created_date");
        let updated_at = NaiveDateTime::parse_from_str(&self.last_edit, "%Y-%m-%dT%H:%M:%SZ")
            .expect("Fail to parse last_edit");
        let published_at =
            NaiveDateTime::parse_from_str(&self.published_date, "%Y-%m-%dT%H:%M:%SZ")
                .expect("Fail to parse published_date");
        let image_url = format!("{}/{}", url, self.content_media[0].content_media_file);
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

#[derive(Debug, Deserialize)]
pub struct AllData {
    results: Vec<Results>,
}

impl AllData {
    pub async fn crawl(url: &str) -> Result<Vec<Results>, reqwest::Error> {
        let path = "/api/berita/all-data/";
        let body = Body {
            paginate: true,
            page_size: 12,
            page: 1,
            order_field: "published_date".to_string(),
            order_direction: "desc".to_string(),
            search_keyword: None,
            post_category: 144,
        };
        match Endpoint::new(url, path).post::<Self, Body>(&body).await {
            Ok(response) => Ok(response.results),
            Err(err) => Err(err),
        }
    }
}
