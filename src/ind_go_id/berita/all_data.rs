use crate::{endpoint::Endpoint, ind_go_id::berita::detail_data::DetailData};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
struct Body {
    paginate: bool,
    page_size: u32,
    page: u32,
    order_field: String,
    order_direction: String,
    search_keyword: Option<String>,
    post_category: u32,
}

#[derive(Debug, Deserialize)]
pub struct AllData {
    results: Vec<DetailData>,
}

impl AllData {
    pub async fn crawl(url: &str) -> Result<Vec<DetailData>, reqwest::Error> {
        let path = "/api/berita/all-data/";
        let body = Body {
            paginate: true,
            page_size: 12,
            page: 1,
            order_field: "published_date".to_string(),
            order_direction: "desc".to_string(),
            search_keyword: None,
            post_category: 144,
        };
        match Endpoint::new(url, path).post::<Self, Body>(&body).await {
            Ok(response) => Ok(response.results),
            Err(err) => Err(err),
        }
    }
}
