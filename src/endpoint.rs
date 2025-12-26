use serde::{Serialize, de::DeserializeOwned};

pub struct Endpoint {
    url: String,
}

impl Endpoint {
    pub fn new(url: &str, path: &str) -> Self {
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
        println!("Requesting {}", self.url);
        match reqwest::get(&self.url).await {
            Ok(response) => {
                println!("Transforming {}", self.url);

                match response.json().await {
                    Ok(data) => Ok(data),
                    Err(err) => Err(err),
                }
            }
            Err(err) => Err(err),
        }
    }

    pub async fn post<T: DeserializeOwned, U: Serialize>(
        self,
        map: &U,
    ) -> Result<T, reqwest::Error> {
        println!("Requesting {}", self.url);
        let client = reqwest::Client::new();
        match client.post(&self.url).json(&map).send().await {
            Ok(response) => {
                println!("Transforming {}", self.url);
                match response.json().await {
                    Ok(data) => Ok(data),
                    Err(err) => Err(err),
                }
            }
            Err(err) => Err(err),
        }
    }
}
