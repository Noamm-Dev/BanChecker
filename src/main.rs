mod punishment_tracker;
mod punishments;
mod state;

use crate::state::AppState;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::routing::get;
use axum::Router;
use serde::Serialize;
use std::env;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpListener;
use tower_http::compression::CompressionLayer;
use tower_http::cors::{Any, CorsLayer};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use crate::punishment_tracker::PunishmentTracker;
use crate::punishments::{punishments, recent_punishments};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database_path = env::var("DATABASE_PATH").unwrap_or_else(|_| "data.db".to_string());
    let state = AppState::new(&database_path).await;

    tokio::spawn(PunishmentTracker::new(state.clone()).await.run());

    let app = Router::new()
        .route("/", get("ok"))
        .route("/punishments", get(punishments))
        .route("/punishments/5min", get(|state| recent_punishments(state, Duration::from_secs(5 * 60))))
        .route("/punishments/15min", get(|state| recent_punishments(state, Duration::from_secs(15 * 60))))
        .layer(CompressionLayer::new())
        .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(10)))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::new().allow_origin(Any).expose_headers(Any))
        .layer(SetResponseHeaderLayer::overriding(HeaderName::from_static("x-source-code"), HeaderValue::from_static(env!("CARGO_PKG_REPOSITORY"))))
        .with_state(state)
        ;

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let address = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&address).await.expect("Failed to bind address");

    tracing::info!("Server listening on {address}");
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
        .await.expect("Server error");
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum ApiResponse<T: Serialize> {
    Ok { success: bool, data: T },
    Err { success: bool, error: String },
}