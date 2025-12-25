use super::berita::GetMainHeadline;

pub struct IndGoId;

impl IndGoId {
    pub async fn crawl(website_code: &str, url: &str) {
        match GetMainHeadline::new(url).await {
            Ok(headline) => println!("Main headline: {:?}", headline),
            Err(err) => eprintln!("Error: {}", err),
        }
    }
}
