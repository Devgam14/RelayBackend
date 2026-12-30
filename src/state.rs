//! Shared, cloneable state for HTTP handlers.
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}
