//! Process configuration loaded from environment variables.

use sqlx::postgres::PgConnectOptions;
use std::{env, fmt, net::Ipv4Addr, num::ParseIntError, str::FromStr};

#[derive(Clone, Debug)]
pub struct Config {
    pub host: Ipv4Addr,
    pub port: u16,
    pub database_url: DatabaseUrl,
}

#[derive(Clone)]
pub struct DatabaseUrl(String);

impl DatabaseUrl {
    pub fn parse(value: Option<String>) -> Result<Self, ConfigError> {
        let url = value
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
            .ok_or(ConfigError::MissingDatabaseUrl)?;

        let is_postgres = url.starts_with("postgres://") || url.starts_with("postgresql://");
        if !is_postgres || PgConnectOptions::from_str(&url).is_err() {
            return Err(ConfigError::InvalidDatabaseUrl);
        }
        Ok(Self(url))
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for DatabaseUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}
impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_values(
            env::var("RELAY_HOST").ok(),
            env::var("RELAY_PORT").ok(),
            env::var("DATABASE_URL").ok(),
        )
    }

    fn from_values(
        host: Option<String>,
        port: Option<String>,
        database_url: Option<String>,
    ) -> Result<Self, ConfigError> {
        let host = host
            .unwrap_or_else(|| "127.0.0.1".to_owned())
            .parse()
            .map_err(|_| ConfigError::InvalidHost)?;
        let port = port
            .unwrap_or_else(|| "3000".to_owned())
            .parse()
            .map_err(ConfigError::InvalidPort)?;
        let database_url = DatabaseUrl::parse(database_url)?;
        Ok(Self {
            host,
            port,
            database_url,
        })
    }
}

#[derive(Debug)]
pub enum ConfigError {
    InvalidHost,
    InvalidPort(ParseIntError),
    MissingDatabaseUrl,
    InvalidDatabaseUrl,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidHost => write!(f, "RELAY_HOST must be a valid IPv4 address"),
            Self::InvalidPort(error) => write!(f, "RELAY_PORT must be a valid port: {error}"),
            Self::MissingDatabaseUrl => write!(f, "DATABASE_URL must be set"),
            Self::InvalidDatabaseUrl => {
                write!(f, "DATABASE_URL must be a valid PostgreSQL connection URL")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_local_development_values() {
        let url = "postgres://user:pass@localhost:5432/testdb";
        let config = Config::from_values(None, None, Some(url.to_owned())).unwrap();
        assert_eq!(config.host, Ipv4Addr::LOCALHOST);
        assert_eq!(config.port, 3000);
        assert_eq!(config.database_url.expose(), url)
    }

    #[test]
    fn rejects_invalid_port() {
        let url = "postgres://user:pass@localhost:5432/testdb";
        assert!(
            Config::from_values(None, Some("not-a-port".to_owned()), Some(url.to_owned())).is_err()
        )
    }

    #[test]
    fn rejects_missing_empty_and_whitespace_database_url() {
        for value in [None, Some(String::new()), Some("   ".to_owned())] {
            assert!(matches!(
                Config::from_values(None, None, value),
                Err(ConfigError::MissingDatabaseUrl)
            ));
        }
    }

    #[test]
    fn accepts_postgresql_scheme() {
        let url = "postgresql://user:pass@localhost:5432/testdb";
        let config = Config::from_values(None, None, Some(url.to_owned())).unwrap();
        assert_eq!(config.database_url.expose(), url);
    }

    #[test]
    fn trims_surrounding_whitespace_from_database_url() {
        let url = "postgres://user:pass@localhost:5432/testdb";
        let config = Config::from_values(None, None, Some(format!("  {url} \n"))).unwrap();
        assert_eq!(config.database_url.expose(), url);
    }

    #[test]
    fn rejects_non_postgres_scheme_and_malformed_database_url() {
        for bad_url in [
            "mysql://user:secret@localhost:3306/testdb",
            "not-a-url-secret",
            "postgres://user:secret@localhost:not-a-port/testdb",
        ] {
            let error = Config::from_values(None, None, Some(bad_url.to_owned()))
                .expect_err("expected invalid database URL error");
            assert!(matches!(error, ConfigError::InvalidDatabaseUrl));
            let rendered = error.to_string();
            assert!(!rendered.contains("secret"));
            assert!(!rendered.contains(bad_url));
        }
    }

    #[test]
    fn redacts_database_url_in_debug_output() {
        let secret = "super-secret-password";
        let url = format!("postgres://user:{secret}@localhost:5432/testdb");
        let config = Config::from_values(None, None, Some(url.clone())).unwrap();

        let debug_config = format!("{config:?}");
        let debug_url = format!("{:?}", config.database_url);

        assert!(debug_config.contains("[REDACTED]"));
        assert!(!debug_config.contains(secret));
        assert!(!debug_config.contains(&url));
        assert_eq!(debug_url, "[REDACTED]");
    }
}
