use serde::{Deserialize, Serialize};

use crate::{endpoint::Endpoint, news::NewNews, websites::WebsiteCategory};

#[derive(Debug, Deserialize)]
struct Data {
    title: String,
    desc: String,
    content: String,
    created_at: String,
    updated_at: String,
    cover_image: String,
    page_url: String,
}

impl Data {
    pub(super) fn to_news(self, website_code: &str, category: &WebsiteCategory) -> NewNews {
        // The format string:
        // %A  - Full weekday name (Tuesday)
        // %e  - Day of the month, space-padded (23)
        // %B  - Full month name (December)
        // %Y  - Four-digit year (2025)
        // %R  - 24-hour time (17:40)
        let format = "%Y-%m-%d %H:%M:%S";
        let created_at = chrono::NaiveDateTime::parse_from_str(&self.created_at, format)
            .expect("Fail to parse created_at");
        let updated_at = chrono::NaiveDateTime::parse_from_str(&self.updated_at, format)
            .expect("Fail to parse updated_at");
        let image_url = format!(
            "https://satudata.jakarta.go.id/backend/uploads/img/{}",
            self.cover_image
        );
        NewNews::new(
            website_code,
            category,
            Some(created_at),
            Some(updated_at),
            Some(created_at.clone()),
            Some(image_url),
            &self.title,
            &self.content,
            &self.page_url,
            Some(self.title.clone()),
            Some(self.desc),
            true,
        )
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct Detail {
    data: Data,
}

#[derive(Debug, Serialize)]
struct Payload {
    kategori: String,
    page_url: String,
}

impl Detail {
    pub(super) async fn crawl(
        url: &str,
        website_code: &str,
        category: &WebsiteCategory,
        page_url: &str,
    ) -> Result<NewNews, reqwest::Error> {
        let path = "/satudata/detail";
        let payload = Payload {
            kategori: "artikel".to_string(),
            page_url: page_url.to_string(),
        };
        match Endpoint::new(url, path)
            .post::<Self, Payload>(&payload)
            .await
        {
            Ok(detail) => Ok(detail.data.to_news(&website_code, &category)),
            Err(err) => {
                eprintln!(" = {:#?}", err);
                Err(err)
            }
        }
    }
}
