use relay::{config::Config, observability, startup, state::AppState};
use sqlx::postgres::PgPoolOptions;
use std::{error::Error, net::SocketAddr};
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    dotenvy::dotenv().ok();
    observability::init_tracing();

    //Getting db url
    let db_url = std::env::var("DATABASE_URL").expect("Database url not set ");

    // Setting up the pool
    let pool_var = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await?;

    let state = AppState {
        pool: pool_var,
        database_url: db_url,
    };

    let config = Config::from_env()?;
    let address = SocketAddr::from((config.host, config.port));
    let app = startup::router(state);
    let listener = TcpListener::bind(address).await?;

    info!(%address, "Relay HTTP server listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    info!("Relay HTTP server stopped");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install terminate handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    info!("Shutdown signal received");
}
