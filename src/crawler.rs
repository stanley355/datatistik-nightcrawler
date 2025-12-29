use diesel::{PgConnection, QueryResult};

use crate::{
    bps::Bps, ind_go_id::IndGoId, kemenkeu::Kemenkeu, kemenpar::Kemenpar,
    satudata_jkt::SatudataJkt, websites::Website,
};

pub struct Crawler;

impl Crawler {
    pub async fn new(connection: &mut PgConnection) {
        let websites: QueryResult<Vec<Website>> = Website::find_all(connection);

        if let Ok(sites) = websites {
            for site in sites {
                match site.code.as_str() {
                    "IND_GO_ID" => {
                        IndGoId::crawl(connection, &site.code, &site.url, &site.category).await
                    }
                    "KEMENKEU" => {
                        Kemenkeu::crawl(connection, &site.code, &site.url, &site.category).await
                    }
                    "KEMENPAR" => {
                        Kemenpar::crawl(connection, &site.code, &site.url, &site.category).await
                    }
                    "SATUDATA_JKT" => {
                        SatudataJkt::crawl(connection, &site.code, &site.url, &site.category).await
                    }
                    "BPS" => {
                        Bps::<()>::crawl(connection, &site.code, &site.url, &site.category).await
                    }
                    _ => println!("Unsupported website code: {}", site.code),
                }
            }
        }
    }
}
