use crate::{
    envs::{IND_GO_ID_API_URL, KEMENKEU_API_URL, KEMENPAR_API_URL},
    schema::websites,
    websites::website_category::WebsiteCategory,
};
use diesel::Insertable;

#[derive(Insertable)]
#[diesel(table_name = websites)]
pub(crate) struct NewWebsite {
    pub code: String,
    category: WebsiteCategory,
    url: String,
    name: String,
    description: Option<String>,
}

impl NewWebsite {
    fn new(
        code: String,
        category: WebsiteCategory,
        url: String,
        name: String,
        description: String,
    ) -> Self {
        Self {
            code,
            category,
            url,
            name,
            description: Some(description),
        }
    }

    pub(super) fn prepare_seeds() -> Vec<Self> {
        let mut seeds = Vec::new();

        let expectation = format!("{} must be set", IND_GO_ID_API_URL);
        let indo_url = std::env::var(IND_GO_ID_API_URL).expect(&expectation);
        seeds.push(Self::new(
            "IND_GO_ID".to_string(),
            WebsiteCategory::Government,
            indo_url,
            "INDONESIA GO ID".to_string(),
            "https://indonesia.go.id".to_string(),
        ));

        let expectation = format!("{} must be set", KEMENKEU_API_URL);
        let indo_url = std::env::var(KEMENKEU_API_URL).expect(&expectation);
        seeds.push(Self::new(
            "KEMENKEU".to_string(),
            WebsiteCategory::Economy,
            indo_url,
            "KEMENTERIAN KEUANGAN".to_string(),
            "https://kemenkeu.go.id".to_string(),
        ));

        let expectation = format!("{} must be set", KEMENPAR_API_URL);
        let indo_url = std::env::var(KEMENPAR_API_URL).expect(&expectation);
        seeds.push(Self::new(
            "KEMENPAR".to_string(),
            WebsiteCategory::Tourism,
            indo_url,
            "KEMENTERIAN PARIWISATA".to_string(),
            "https://kemenpar.go.id".to_string(),
        ));
        seeds
    }
}
