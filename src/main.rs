use relay::{config::Config, database, observability, startup, state::AppState};
use std::{error::Error, net::SocketAddr};
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    dotenvy::dotenv().ok();
    observability::init_tracing();

    let config = Config::from_env()?;
    let pool = database::pool::create_pool(config.database_url.expose())
        .await
        .map_err(|error| {
            format!(
                "failed to connect to database: {}",
                database::pool::describe_db_error(&error)
            )
        })?;
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|error| match error {
            sqlx::migrate::MigrateError::Execute(inner) => format!(
                "failed to run database migrations: {}",
                database::pool::describe_db_error(&inner)
            ),
            sqlx::migrate::MigrateError::Source(_) => {
                "failed to read database migration files".to_owned()
            }
            _ => "failed to run database migrations".to_owned(),
        })?;
    let state = AppState { pool };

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
