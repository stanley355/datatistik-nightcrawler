use chrono::NaiveDate;
use serde::Deserialize;

use crate::{
    bps::Bps, endpoint::Endpoint, envs::BPS_API_KEY, news::NewNews, websites::WebsiteCategory,
};

#[derive(Debug, Deserialize)]
pub(super) struct PressReleaseList {
    brs_id: u32,
    title: String,
    r#abstract: String,
    rl_date: String,
    thumbnail: String,
}

impl PressReleaseList {
    pub(super) fn to_news(self, website_code: &str, category: &WebsiteCategory) -> NewNews {
        let release_date = NaiveDate::parse_from_str(&self.rl_date, "%Y-%m-%d")
            .map(|date| date.and_hms_opt(0, 0, 0).unwrap())
            .expect("Invalid date format");
        let slug = format!("pressrelease-{}", self.brs_id);
        NewNews::new(
            website_code,
            category,
            Some(release_date),
            Some(release_date.clone()),
            Some(release_date.clone()),
            Some(self.thumbnail),
            &self.title,
            &self.r#abstract,
            &slug,
            Some(self.title.clone()),
            Some(self.r#abstract.clone()),
            true,
        )
    }
}

type BpsPressReleaseList = Bps<Vec<PressReleaseList>>;

impl PressReleaseList {
    pub async fn crawl(url: &str) -> Result<BpsPressReleaseList, reqwest::Error> {
        let expectation = format!("{} must be set", BPS_API_KEY);
        let bps_api_key = std::env::var(BPS_API_KEY).expect(&expectation);
        let path = format!(
            "/api/list/model/pressrelease/domain/0000/page/1/key/{}",
            bps_api_key
        );
        match Endpoint::new(url, &path).get::<BpsPressReleaseList>().await {
            Ok(response) => Ok(response),
            Err(err) => {
                eprintln!("Hoai {}", err);
                Err(err)
            }
        }
    }
}
