use crate::{db, websites::Website};

pub struct Seed;

impl Seed {
    pub fn run() {
        let db_connection = &mut db::establish_connection();

        Website::run_seed(db_connection);
    }
}
