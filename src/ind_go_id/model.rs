use diesel::PgConnection;

use crate::{news::News, websites::WebsiteCategory};

use super::berita::{AllData, GetMainHeadline};

pub struct IndGoId;

impl IndGoId {
    pub async fn crawl(
        connection: &mut PgConnection,
        website_code: &str,
        url: &str,
        category: &WebsiteCategory,
    ) {
        match GetMainHeadline::crawl(url).await {
            Ok(detail) => {
                match News::create_or_update(
                    connection,
                    &detail.to_news(url, website_code, category),
                ) {
                    Ok(news) => println!("Saved news: {}", &news.title),
                    Err(err) => eprintln!("Error: {}", err),
                }
            }
            Err(err) => eprintln!("Error: {}", err),
        }
        match AllData::crawl(url).await {
            Ok(details) => {
                for detail in details {
                    match News::create_or_update(
                        connection,
                        &detail.to_news(url, website_code, category),
                    ) {
                        Ok(news) => println!("Saved news: {}", &news.title),
                        Err(err) => eprintln!("Error: {}", err),
                    }
                }
            }
            Err(err) => eprintln!("Error: {}", err),
        }
    }
}
