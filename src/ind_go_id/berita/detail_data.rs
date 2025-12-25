use crate::endpoint::Endpoint;
use crate::envs::IND_GO_ID_API_URL;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct DetailData {
    post_title: String,
    post_content: String,
    created_date: String,
    last_edit: String,
    published_date: String,
}

impl DetailData {
    pub(super) async fn new(permalink: &str) -> Result<Self, reqwest::Error> {
        let expectation = format!("{} must be set", IND_GO_ID_API_URL);
        let url = std::env::var(IND_GO_ID_API_URL).expect(&expectation);

        let path = format!("/berita/detail-data/{}", permalink);
        Endpoint::new(url, &path).get().await
    }
}
