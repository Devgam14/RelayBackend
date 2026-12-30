use crate::{
    routes::{health, ready},
    state::AppState,
};
use axum::{Router, routing::get};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/ready", get(ready::ready))
        .with_state(state)
}
