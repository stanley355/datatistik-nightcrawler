use crate::endpoint::Endpoint;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct ContentMedia {
    content_media_file: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DetailData {
    post_title: String,
    post_content: String,
    created_date: String,
    last_edit: String,
    published_date: String,
    content_media: ContentMedia,
}

impl DetailData {
    pub(super) async fn new(url: &str, permalink: &str) -> Result<Self, reqwest::Error> {
        let path = format!("/api/berita/detail-data/{}", permalink);
        Endpoint::new(url, &path).get().await
    }
}
