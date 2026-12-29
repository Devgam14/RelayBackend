use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use relay::{startup, state::AppState};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
#[tokio::test]
async fn health_route_returns_json_ok() {
    //Getting db url
    let db_url = std::env::var("DATABASE_URL").expect("Database url not set ");

    // Setting up the pool
    let pool_var = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("Pool not available test module health");
    let state = AppState {
        pool: pool_var,
        database_url: db_url,
    };

    let response = startup::router(state)
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "application/json");
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(&body[..], br#"{"status":"ok"}"#);
}
