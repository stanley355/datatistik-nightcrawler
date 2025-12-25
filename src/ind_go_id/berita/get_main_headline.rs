use super::detail_data::DetailData;
use crate::endpoint::Endpoint;
use crate::envs::IND_GO_ID_API_URL;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Results {
    content_permalink: String,
}

#[derive(Debug, Deserialize)]
pub struct GetMainHeadline {
    results: Results,
}

impl GetMainHeadline {
    pub async fn new(url: &str) -> Result<DetailData, reqwest::Error> {
        let path = "/api/berita/get-main-headline/";
        match Endpoint::new(url, path).get::<Self>().await {
            Ok(response) => match DetailData::new(url, &response.results.content_permalink).await {
                Ok(detail_data) => Ok(detail_data),
                Err(err) => Err(err),
            },
            Err(err) => Err(err),
        }
    }
}
