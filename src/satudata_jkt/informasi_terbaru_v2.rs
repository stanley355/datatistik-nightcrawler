use crate::{
    endpoint::Endpoint, news::NewNews, satudata_jkt::detail::Detail, websites::WebsiteCategory,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub(super) struct Item {
    page_url: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct InformasiTerbaruV2 {
    pub items: Vec<Item>,
}

#[allow(non_snake_case)]
#[derive(Debug, Serialize)]
struct Payload {
    menu: String,
    orderTanggal: String,
    page_no: u32,
}

impl InformasiTerbaruV2 {
    pub async fn crawl(
        url: &str,
        website_code: &str,
        category: &WebsiteCategory,
    ) -> Result<Vec<NewNews>, reqwest::Error> {
        let path = "/satudata/informasi-terbaru-v2";
        let payload = Payload {
            menu: "semua".to_string(),
            orderTanggal: "desc".to_string(),
            page_no: 1,
        };
        match Endpoint::new(url, path)
            .post::<Self, Payload>(&payload)
            .await
        {
            Ok(response) => {
                let mut new_collection: Vec<NewNews> = Vec::new();
                for item in response.items {
                    match Detail::crawl(url, &website_code, &category, &item.page_url).await {
                        Ok(article) => new_collection.push(article),
                        Err(err) => {
                            eprintln!("Failed to fetch article: {}", err);
                            continue;
                        }
                    };
                }
                Ok(new_collection)
            }
            Err(err) => {
                eprintln!(" = {:#?}", err);
                Err(err)
            }
        }
    }
}
