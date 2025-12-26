use diesel::PgConnection;

use crate::{kemenkeu::berita::BeritaUtama, news::News, websites::WebsiteCategory};

pub struct Kemenkeu;

impl Kemenkeu {
    pub async fn crawl(
        connection: &mut PgConnection,
        website_code: &str,
        url: &str,
        category: &WebsiteCategory,
    ) {
        match BeritaUtama::crawl(url).await {
            Ok(berita_utama) => {
                for berita in berita_utama {
                    match News::create_or_update(
                        connection,
                        &berita.to_news(website_code, category, true),
                    ) {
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
