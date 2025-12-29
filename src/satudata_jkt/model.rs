use diesel::PgConnection;

// use super::articles::Articles;
use crate::{
    news::News, satudata_jkt::informasi_terbaru_v2::InformasiTerbaruV2, websites::WebsiteCategory,
};

pub struct SatudataJkt;

impl SatudataJkt {
    pub async fn crawl(
        connection: &mut PgConnection,
        website_code: &str,
        url: &str,
        category: &WebsiteCategory,
    ) {
        match InformasiTerbaruV2::crawl(url, website_code, category).await {
            Ok(articles) => {
                for art in articles {
                    match News::create_or_update(connection, &art) {
                        Ok(news) => println!("Saved news: {}", &news.title),
                        Err(err) => eprintln!("Error: {}", err),
                    }
                }
            }
            Err(err) => {
                dbg!("Error crawling BeritaUtama: {}", err);
            }
        }
    }
}
