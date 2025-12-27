use diesel::PgConnection;

use super::articles::Articles;
use crate::{news::News, websites::WebsiteCategory};

pub struct Kemenpar;

impl Kemenpar {
    pub async fn crawl(
        connection: &mut PgConnection,
        website_code: &str,
        url: &str,
        category: &WebsiteCategory,
    ) {
        match Articles::crawl(url, website_code, category).await {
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
