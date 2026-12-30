use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use relay::{startup, state::AppState};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

#[tokio::test]
async fn health_route_returns_json_ok() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://127.0.0.1:1/relay")
        .expect("valid lazy postgres URL");
    let state = AppState { pool };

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
