use crate::{endpoint::Endpoint, news::NewNews, websites::WebsiteCategory};
use serde::Deserialize;

#[allow(non_snake_case)]
#[derive(Debug, Deserialize)]
pub struct Content {
    Title: String,
    ImageLandscape: String,
    Description: String,
    ShortDescription: String,
    SlugUrl: String,
    DocumentPublishFrom: String,
    DocumentCreatedWhen: String,
}

impl Content {
    pub fn to_news(
        self,
        website_code: &str,
        category: &WebsiteCategory,
        is_headline: bool,
    ) -> NewNews {
        // The format string:
        // %A  - Full weekday name (Tuesday)
        // %e  - Day of the month, space-padded (23)
        // %B  - Full month name (December)
        // %Y  - Four-digit year (2025)
        // %R  - 24-hour time (17:40)
        let format = "%A, %e %B %Y %R";
        let created_at = chrono::NaiveDateTime::parse_from_str(&self.DocumentCreatedWhen, format)
            .expect("Fail to parse DocumentCreatedWhen");
        let updated_at = chrono::NaiveDateTime::parse_from_str(&self.DocumentCreatedWhen, format)
            .expect("Fail to parse DocumentCreatedWhen");
        let published_at = chrono::NaiveDateTime::parse_from_str(&self.DocumentPublishFrom, format)
            .expect("Fail to parse DocumentPublishFrom");
        NewNews::new(
            website_code,
            category,
            Some(created_at),
            Some(updated_at),
            Some(published_at),
            Some(self.ImageLandscape),
            &self.Title,
            &self.Description,
            &self.SlugUrl.to_lowercase(),
            Some(self.Title.clone()),
            Some(self.ShortDescription),
            is_headline,
        )
    }
}

#[allow(non_snake_case)]
#[derive(Debug, Deserialize)]
pub struct Data {
    pub Content: Vec<Content>,
}

#[allow(non_snake_case)]
#[derive(Debug, Deserialize)]
pub struct BeritaUtama {
    pub Data: Data,
}

impl BeritaUtama {
    pub async fn crawl(url: &str) -> Result<Vec<Content>, reqwest::Error> {
        let path = "/SinglePage/Pagination";
        let query = "p=/Pages/Informasi-Publik/Publikasi/Berita-Utama&lang=id&page=1";
        match Endpoint::new(url, path).query(query).get::<Self>().await {
            Ok(response) => Ok(response.Data.Content),
            Err(err) => Err(err),
        }
    }
}
