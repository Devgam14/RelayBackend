//! Process liveness endpoint.

use axum::{Json, http::StatusCode};
use serde::Serialize;

/// HTTP response body returned by `GET /health`.
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}

/// Reports whether the HTTP process is alive and able to handle requests.
pub async fn health() -> (StatusCode, Json<HealthResponse>) {
    (StatusCode::OK, Json(HealthResponse { status: "ok" }))
}
