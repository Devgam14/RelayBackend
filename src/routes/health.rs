use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use sqlx::PgPool;

use crate::state::AppState;

#[derive(Serialize)]
pub struct HealthResponse {
    status: &'static str,
}
enum DatabaseState {
    Active,
    Inactive,
}

async fn check_database(pool: PgPool) -> DatabaseState {
    match sqlx::query("SELECT 1").execute(&pool).await {
        Ok(_) => DatabaseState::Active,
        Err(_) => {
            tracing::error!("Database check failed");
            DatabaseState::Inactive
        }
    }
}

pub async fn health(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    match check_database(state.pool).await {
        DatabaseState::Active => (StatusCode::OK, Json(HealthResponse { status: "Ok" })),
        DatabaseState::Inactive => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(HealthResponse {
                status: "Service Not Available ",
            }),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::postgres::PgPoolOptions;
    #[tokio::test]
    async fn check_database_ok() {
        let url = std::env::var("DATABASE_URL").expect("Database url not set");
        let pool = PgPoolOptions::new().connect(&url).await.unwrap();

        let state = check_database(pool).await;

        assert!(matches!(state, DatabaseState::Active));
    }
    #[tokio::test]
    async fn health_returns_ok() {
        //Getting db url
        let db_url = std::env::var("DATABASE_URL").expect("Database url not set ");

        // Setting up the pool
        let pool_var = PgPoolOptions::new()
            .max_connections(5)
            .connect(&db_url)
            .await
            .expect("Pool not found");
        let state = AppState {
            pool: pool_var,
            database_url: db_url,
        };
        let (status, Json(body)) = health(State(state)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.status, "ok");
    }
}
