use diesel::PgConnection;
use serde::Deserialize;

use crate::{bps::press_release::PressReleaseList, news::News, websites::WebsiteCategory};

#[allow(unused)]
#[derive(Debug, Deserialize)]
pub struct BpsPagination {
    page: u32,
    pages: u32,
    per_page: u32,
    count: u32,
    total: u32,
}

#[allow(unused)]
#[derive(Debug, Deserialize)]
pub struct Bps<T> {
    status: String,
    pub data: (BpsPagination, T),
}

impl<T> Bps<T> {
    pub async fn crawl(
        connection: &mut PgConnection,
        website_code: &str,
        url: &str,
        category: &WebsiteCategory,
    ) {
        match PressReleaseList::crawl(url).await {
            Ok(bps) => {
                for pressrelease in bps.data.1 {
                    let new_news = pressrelease.to_news(website_code, category);
                    match News::create_or_update(connection, &new_news) {
                        Ok(news) => println!("Saved news: {}", &news.title),
                        Err(err) => eprintln!("Error: {}", err),
                    }
                }
                return ();
            }
            Err(_) => (),
        }
    }
}
