mod bps;
mod crawler;
mod db;
mod endpoint;
mod envs;
mod ind_go_id;
mod kemenkeu;
mod kemenpar;
mod news;
mod satudata_jkt;
mod schema;
mod websites;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let connection = &mut db::establish_connection();

    let run_seed = std::env::var(envs::RUN_SEED).expect("RUN_SEED must be et");
    if run_seed == "true" {
        websites::Website::run_seed(connection);
    }

    crawler::Crawler::new(connection).await;
}
