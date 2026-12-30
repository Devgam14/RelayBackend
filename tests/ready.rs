use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use relay::{config::DatabaseUrl, database::pool::create_pool, startup, state::AppState};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

#[tokio::test]
async fn ready_route_returns_service_unavailable_when_database_is_unavailable() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://127.0.0.1:1/relay")
        .expect("valid lazy postgres URL");
    pool.close().await;

    let state = AppState { pool };

    let response = startup::router(state)
        .oneshot(
            Request::builder()
                .uri("/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.headers()["content-type"], "application/json");
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        &body[..],
        br#"{"status":"not_ready","checks":{"database":"unavailable"}}"#
    );
}

#[tokio::test]
async fn ready_route_returns_json_ok_when_database_is_available() {
    dotenvy::dotenv().ok();
    let db_url = DatabaseUrl::parse(std::env::var("DATABASE_URL").ok())
        .expect("DATABASE_URL must be set to a valid PostgreSQL connection URL");
    let pool = create_pool(db_url.expose())
        .await
        .expect("failed to connect to database");

    let state = AppState { pool };

    let response = startup::router(state)
        .oneshot(
            Request::builder()
                .uri("/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "application/json");
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        &body[..],
        br#"{"status":"ready","checks":{"database":"ok"}}"#
    );
}
