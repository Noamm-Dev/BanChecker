use std::net::SocketAddr;
use axum::extract::ConnectInfo;
use axum::Json;
use rand::random;
use serde::Serialize;
use crate::ApiResponse;

#[derive(Serialize)]
pub struct TestResponse {
    message: String,
    ip: String
}

pub async fn test(ConnectInfo(_addr): ConnectInfo<SocketAddr>) -> Json<ApiResponse<TestResponse>> {
    let response = if random::<u8>() % 2 == 0 {
        ApiResponse::Ok {
            success: true,
            data: TestResponse {
                message: "Welcome to Rust API!".to_string(),
                ip: _addr.ip().to_string()
            }
        }
    }
    else {
        ApiResponse::Err {
            success: false,
            error: "Error!".to_string()
        }
    };

    Json(response)
}