use crate::{endpoint::Endpoint, news::NewNews, websites::WebsiteCategory};
use chrono::NaiveDateTime;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Results {
    title: String,
    image: String,
    description: String,
    upload_on: String,
    date_modified: String,
    published_date: String,
}

impl Results {
    fn to_news(self, url: &str, code: &str, category: &WebsiteCategory) -> NewNews {
        let fmt = "%Y-%m-%dT%H:%M:%S%.fZ";
        let created_at =
            NaiveDateTime::parse_from_str(&self.upload_on, fmt).expect("Fail to parse upload_on");
        let updated_at = NaiveDateTime::parse_from_str(&self.date_modified, fmt)
            .expect("Fail to parse date_modified");
        let published_at =
            NaiveDateTime::parse_from_str(&self.published_date, "%Y-%m-%dT%H:%M:%SZ")
                .expect("Fail to parse published_date");
        let image_url = format!("{}/{}", url, self.image);
        NewNews::new(
            code,
            category,
            Some(created_at),
            Some(updated_at),
            Some(published_at),
            Some(image_url),
            &self.title,
            &self.description,
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct GetAllHeadlinePublic {
    results: Vec<Results>,
}

impl GetAllHeadlinePublic {
    pub async fn crawl(
        url: &str,
        code: &str,
        category: &WebsiteCategory,
    ) -> Result<Vec<NewNews>, reqwest::Error> {
        let path = "/api/foto/get-all-headline-public/";
        match Endpoint::new(url, path).get::<Self>().await {
            Ok(response) => {
                let news_vec = response
                    .results
                    .into_iter()
                    .map(|headline| headline.to_news(url, code, category))
                    .collect();
                Ok(news_vec)
            }
            Err(err) => Err(err),
        }
    }
}
