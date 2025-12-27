use super::article::Article;
use crate::{endpoint::Endpoint, news::NewNews, websites::WebsiteCategory};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Data {
    slug: String,
}

#[derive(Debug, Deserialize)]
pub struct Articles {
    pub data: Vec<Data>,
}

impl Articles {
    pub async fn crawl(
        url: &str,
        website_code: &str,
        category: &WebsiteCategory,
    ) -> Result<Vec<NewNews>, reqwest::Error> {
        let path = "/api/v1/articles";
        let query = "pageSize=8&query=&filterData=%7B%22category_id%22%3A%5B50%5D%2C%22tags_id%22%3A%5B%5D%2C%22cards_id%22%3A%5B%5D%2C%22dpp_id%22%3A%5B%5D%7D&order_by=published_at&order_dir=desc&pageIndex=0";
        match Endpoint::new(url, path).query(query).get::<Self>().await {
            Ok(response) => {
                let mut new_collection: Vec<NewNews> = Vec::new();
                for data in response.data {
                    match Article::crawl(url, &data.slug, website_code, category).await {
                        Ok(article) => new_collection.push(article),
                        Err(err) => {
                            eprintln!("Failed to fetch article: {}", err);
                            continue;
                        }
                    };
                }
                Ok(new_collection)
            }
            Err(err) => Err(err),
        }
    }
}
