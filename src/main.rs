mod crawler;
mod db;
mod schema;
mod seed;
mod websites;

fn main() {
    dotenvy::dotenv().ok();

    seed::Seed::seed_websites();
}
