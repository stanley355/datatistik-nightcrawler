use crate::endpoint::Endpoint;
use crate::envs::IND_GO_ID_API_URL;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Results {
    post_title: String,
    taiching: String,
    published_date: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct GetMainHeadline {
    results: Results,
}

impl GetMainHeadline {
    pub(super) async fn new() -> Result<Self, reqwest::Error> {
        let expectation = format!("{} must be set", IND_GO_ID_API_URL);
        let url = std::env::var(IND_GO_ID_API_URL).expect(&expectation);

        Endpoint::new(url, "/berita/get-main-headline/").get().await
    }
}
