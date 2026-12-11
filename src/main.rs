mod routes;

use crate::routes::health::health_check;
use crate::routes::test::test;
use axum::http::StatusCode;
use axum::routing::get;
use axum::Router;
use serde::Serialize;
use std::env;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpListener;
use tower_http::compression::CompressionLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let app = Router::new()
        .route("/", get("Hello World!"))
        .route("/health", get(health_check))
        .route("/test", get(test))
        .layer(CompressionLayer::new())
        .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(10)))
        .layer(TraceLayer::new_for_http())
        ;

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let address = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&address).await.expect("Failed to bind address");

    tracing::info!("Server listening on {address}");
    axum::serve(
        listener, app
            .into_make_service_with_connect_info::<SocketAddr>()
    ).await.expect("Server error");
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum ApiResponse<T: Serialize> {
    Ok { success: bool, data: T },
    Err { success: bool, error: String },
}