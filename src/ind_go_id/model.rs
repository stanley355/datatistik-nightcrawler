use super::get_main_headline::GetMainHeadline;

pub struct IndGoId;

impl IndGoId {
    pub async fn crawl() {
        match GetMainHeadline::new().await {
            Ok(headline) => println!("Main headline: {:?}", headline),
            Err(err) => eprintln!("Error: {}", err),
        }
    }
}
