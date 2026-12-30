//! Readiness probe checking required service dependencies.

use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use sqlx::PgPool;

use crate::state::AppState;

/// HTTP response body returned by `GET /ready`.
#[derive(Debug, Serialize)]
pub struct ReadyResponse {
    pub status: &'static str,
    pub checks: ReadinessChecks,
}

/// Dependency check results reported by `GET /ready`.
#[derive(Debug, Serialize)]
pub struct ReadinessChecks {
    pub database: &'static str,
}

enum DependencyState {
    Ready,
    Unavailable,
}

impl DependencyState {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Ready => "ok",
            Self::Unavailable => "unavailable",
        }
    }

    fn is_ready(&self) -> bool {
        matches!(self, Self::Ready)
    }
}

async fn check_database(pool: &PgPool) -> DependencyState {
    match sqlx::query("SELECT 1").execute(pool).await {
        Ok(_) => DependencyState::Ready,
        Err(error) => {
            let reason = crate::database::pool::describe_db_error(&error);
            tracing::error!(reason, "Database readiness check failed");
            DependencyState::Unavailable
        }
    }
}

/// Checks required runtime dependencies and reports service readiness.
pub async fn ready(State(state): State<AppState>) -> (StatusCode, Json<ReadyResponse>) {
    let database = check_database(&state.pool).await;
    let is_ready = database.is_ready();

    let status_code = if is_ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    let body = ReadyResponse {
        status: if is_ready { "ready" } else { "not_ready" },
        checks: ReadinessChecks {
            database: database.as_str(),
        },
    };

    (status_code, Json(body))
}
