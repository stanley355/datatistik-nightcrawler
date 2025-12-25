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
    pub async fn new() -> Result<DetailData, reqwest::Error> {
        let expectation = format!("{} must be set", IND_GO_ID_API_URL);
        let url = std::env::var(IND_GO_ID_API_URL).expect(&expectation);

        let path = "/berita/get-main-headline/";
        match Endpoint::new(url, path).get::<Self>().await {
            Ok(response) => match DetailData::new(&response.results.content_permalink).await {
                Ok(detail_data) => Ok(detail_data),
                Err(err) => Err(err),
            },
            Err(err) => Err(err),
        }
    }
}
