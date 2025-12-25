use diesel::prelude::*;

use crate::envs;

pub fn establish_connection() -> PgConnection {
    let database_url = std::env::var(envs::DATABASE_URL).expect("DATABASE_URL must be set");
    PgConnection::establish(&database_url)
        .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
}
