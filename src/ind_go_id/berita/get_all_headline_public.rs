use super::detail_data::DetailData;
use crate::endpoint::Endpoint;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct GetAllHeadlinePublic {
    results: Vec<DetailData>,
}

impl GetAllHeadlinePublic {
    pub async fn crawl(url: &str) -> Result<Vec<DetailData>, reqwest::Error> {
        let path = "/api/berita/get-all-headline-public/";
        match Endpoint::new(url, path).get::<Self>().await {
            Ok(response) => Ok(response.results),
            Err(err) => Err(err),
        }
    }
}
