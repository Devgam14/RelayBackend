use std::time::Duration;

use sqlx::{PgPool, postgres::PgPoolOptions};

pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(database_url)
        .await
}

/// Returns a credential-safe summary of a SQLx error for logs and startup errors.
pub fn describe_db_error(error: &sqlx::Error) -> &'static str {
    match error {
        sqlx::Error::Configuration(_) => "invalid database configuration",
        sqlx::Error::Database(_) => "database returned an error",
        sqlx::Error::Io(_) => "database I/O error",
        sqlx::Error::Tls(_) => "database TLS error",
        sqlx::Error::PoolTimedOut => "database connection timed out",
        sqlx::Error::PoolClosed => "database connection pool is closed",
        _ => "database error",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describe_db_error_redacts_inner_details() {
        let secret = "super-secret-password";
        let config_err = sqlx::Error::Configuration(secret.into());
        assert_eq!(
            describe_db_error(&config_err),
            "invalid database configuration"
        );
        assert!(!describe_db_error(&config_err).contains(secret));
        assert_eq!(
            describe_db_error(&sqlx::Error::PoolTimedOut),
            "database connection timed out"
        );
        assert_eq!(
            describe_db_error(&sqlx::Error::PoolClosed),
            "database connection pool is closed"
        );
    }
}
