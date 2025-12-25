use diesel::{PgConnection, QueryResult};

use crate::{ind_go_id::IndGoId, websites::Website};

pub struct Crawler;

impl Crawler {
    pub async fn new(connection: &mut PgConnection) {
        let websites: QueryResult<Vec<Website>> = Website::find_all(connection);

        if let Ok(sites) = websites {
            for site in sites {
                match site.code.as_str() {
                    "IND_GO_ID" => IndGoId::crawl(&site.code, &site.url).await,
                    _ => println!("Unsupported website code: {}", site.code),
                }
            }
        }
    }
}
