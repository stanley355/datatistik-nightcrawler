use diesel::PgConnection;

use crate::{ind_go_id::berita::GetAllHeadlinePublic, news::News, websites::WebsiteCategory};

use super::berita::GetMainHeadline;

pub struct IndGoId;

impl IndGoId {
    pub async fn crawl(
        connection: &mut PgConnection,
        website_code: &str,
        url: &str,
        category: &WebsiteCategory,
    ) {
        match GetMainHeadline::crawl(url).await {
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

        match GetAllHeadlinePublic::crawl(url, website_code, category).await {
            Ok(details) => details
                .into_iter()
                .map(
                    |new_news| match News::create_or_update(connection, &new_news) {
                        Ok(news) => println!("Saved news: {}", &news.title),
                        Err(err) => eprintln!("Error: {}", err),
                    },
                )
                .collect(),
            Err(err) => eprintln!("Error: {}", err),
        }
    }
}
