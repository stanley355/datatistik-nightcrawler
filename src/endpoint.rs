use serde::de::DeserializeOwned;

pub struct Endpoint {
    url: String,
}

impl Endpoint {
    pub fn new(url: String, path: &str) -> Self {
        Self {
            url: format!("{}{}", url, path),
        }
    }

    pub fn query(mut self, query: &str) -> Self {
        self.url.push('?');
        self.url.push_str(query);
        self
    }

    pub async fn get<T: DeserializeOwned>(self) -> Result<T, reqwest::Error> {
        match reqwest::get(&self.url).await {
            Ok(response) => match response.json().await {
                Ok(data) => Ok(data),
                Err(err) => Err(err),
            },
            Err(err) => Err(err),
        }
    }
}
