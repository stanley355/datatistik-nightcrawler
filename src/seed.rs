use crate::{db, websites::Website};

pub struct Seed;

impl Seed {
    pub fn seed_websites() {
        let db_connection = &mut db::establish_connection();

        Website::run_seed(db_connection);
    }
}
