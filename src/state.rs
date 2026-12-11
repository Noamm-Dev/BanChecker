use std::env;
use reqwest::Client;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};
use std::str::FromStr;
use std::time::Duration;

#[derive(Clone)]
pub struct AppState {
    pub http: Client,
    pub db: SqlitePool,
    pub hypixel_key: String
}

impl AppState {
    pub async fn new(database_url: &str) -> Self {
        let http = Client::builder()
            .user_agent(concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(10))
            .build().expect("Failed to build HTTP client");
        
        let hypixel_key = env::var("HYPIXEL_API_KEY").expect("HYPIXEL_API_KEY must be set");

        let options = SqliteConnectOptions::from_str(database_url).expect("Invalid DATABASE_URL").create_if_missing(true);
        let db = SqlitePool::connect_with(options).await.expect("Failed to connect to database");

        Self { http, hypixel_key, db }
    }
}