use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthResponse { healthy: bool }
pub async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse { healthy: true })
}