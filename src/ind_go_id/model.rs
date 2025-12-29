use diesel::PgConnection;

use crate::{news::News, websites::WebsiteCategory};

use super::berita::{AllData, GetAllHeadlinePublic};

pub struct IndGoId;

impl IndGoId {
    pub async fn crawl(
        connection: &mut PgConnection,
        website_code: &str,
        url: &str,
        category: &WebsiteCategory,
    ) {
        match AllData::crawl(url).await {
            Ok(details) => {
                for detail in details {
                    match News::create_or_update(
                        connection,
                        &detail.to_news(url, website_code, category, false),
                    ) {
                        Ok(news) => println!("Saved news: {}", &news.title),
                        Err(err) => eprintln!("Error: {}", err),
                    }
                }
            }
            Err(err) => eprintln!("Error: {}", err),
        }
        match GetAllHeadlinePublic::crawl(url).await {
            Ok(details) => {
                for detail in details {
                    match News::create_or_update(
                        connection,
                        &detail.to_news(url, website_code, category, true),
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
