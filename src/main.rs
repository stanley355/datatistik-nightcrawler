mod db;
mod endpoint;
mod envs;
mod ind_go_id;
mod news;
mod schema;
mod seed;
mod websites;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    // ind_go_id::IndGoId::crawl().await
    // seed::Seed::run();
}
