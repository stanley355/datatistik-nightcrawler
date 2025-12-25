use serde::de::DeserializeOwned;

pub struct Endpoint {
    url: String,
}

impl Endpoint {
    pub fn new(url: String) -> Self {
        Self { url }
    }

    pub fn query(mut self, query: &str) -> Self {
        self.url.push('?');
        self.url.push_str(query);
        self
    }

    pub async fn get<T: DeserializeOwned>(self) -> Result<T, reqwest::Error> {
        reqwest::get(&self.url).await?.json().await
    }
}

pub trait EndpointCrawler {
    const BASE_URL: &'static str;

    fn path(path: &str) -> Endpoint {
        Endpoint::new(format!("{}{}", Self::BASE_URL, path))
    }
}
