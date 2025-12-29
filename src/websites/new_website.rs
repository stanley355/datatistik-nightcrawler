use crate::{
    envs::{
        BPS_API_URL, IND_GO_ID_API_URL, KEMENKEU_API_URL, KEMENPAR_API_URL, SATUDATA_JKT_API_URL,
    },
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

        let mut expectation = format!("{} must be set", IND_GO_ID_API_URL);
        let indo_url = std::env::var(IND_GO_ID_API_URL).expect(&expectation);
        seeds.push(Self::new(
            "IND_GO_ID".to_string(),
            WebsiteCategory::Government,
            indo_url,
            "INDONESIA GO ID".to_string(),
            "https://indonesia.go.id".to_string(),
        ));

        expectation = format!("{} must be set", KEMENKEU_API_URL);
        let kemenkeu_url = std::env::var(KEMENKEU_API_URL).expect(&expectation);
        seeds.push(Self::new(
            "KEMENKEU".to_string(),
            WebsiteCategory::Economy,
            kemenkeu_url,
            "KEMENTERIAN KEUANGAN".to_string(),
            "https://kemenkeu.go.id".to_string(),
        ));

        expectation = format!("{} must be set", KEMENPAR_API_URL);
        let kemenpar_url = std::env::var(KEMENPAR_API_URL).expect(&expectation);
        seeds.push(Self::new(
            "KEMENPAR".to_string(),
            WebsiteCategory::Tourism,
            kemenpar_url,
            "KEMENTERIAN PARIWISATA".to_string(),
            "https://kemenpar.go.id".to_string(),
        ));

        expectation = format!("{} must be set", SATUDATA_JKT_API_URL);
        let satudata_jkt_url = std::env::var(SATUDATA_JKT_API_URL).expect(&expectation);
        seeds.push(Self::new(
            "SATUDATA_JKT".to_string(),
            WebsiteCategory::Statistics,
            satudata_jkt_url,
            "SATUDATA JAKARTA".to_string(),
            "https://satudata.jakarta.go.id".to_string(),
        ));

        expectation = format!("{} must be set", BPS_API_URL);
        let bps_api_url = std::env::var(BPS_API_URL).expect(&expectation);
        seeds.push(Self::new(
            "BPS".to_string(),
            WebsiteCategory::Statistics,
            bps_api_url,
            "BADAN PUSAT STATISTIK".to_string(),
            "https://bps.go.id".to_string(),
        ));
        seeds
    }
}
