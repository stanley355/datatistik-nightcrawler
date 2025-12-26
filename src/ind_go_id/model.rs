use diesel::PgConnection;

use crate::{news::News, websites::WebsiteCategory};

use super::berita::{DetailData, GetMainHeadline};

pub struct IndGoId;

impl IndGoId {
    pub async fn crawl(
        connection: &mut PgConnection,
        website_code: &str,
        url: &str,
        category: &WebsiteCategory,
    ) {
        match GetMainHeadline::new(url).await {
            Ok(headline_detail) => {
                match News::create_or_update(
                    connection,
                    &headline_detail.to_news(url, website_code, category),
                ) {
                    Ok(news) => println!("Saved news: {}", &news.title),
                    Err(err) => eprintln!("Error: {}", err),
                }
            }
            Err(err) => eprintln!("Error: {}", err),
        }
    }
}
