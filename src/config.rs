//! Process configuration loaded from environment variables.

use std::{env, net::Ipv4Addr, num::ParseIntError};

#[derive(Clone, Debug)]
pub struct Config {
    pub host: Ipv4Addr,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_values(env::var("RELAY_HOST").ok(), env::var("RELAY_PORT").ok())
    }

    fn from_values(host: Option<String>, port: Option<String>) -> Result<Self, ConfigError> {
        let host = host
            .unwrap_or_else(|| "127.0.0.1".to_owned())
            .parse()
            .map_err(|_| ConfigError::InvalidHost)?;
        let port = port
            .unwrap_or_else(|| "3000".to_owned())
            .parse()
            .map_err(ConfigError::InvalidPort)?;
        Ok(Self { host, port })
    }
}

#[derive(Debug)]
pub enum ConfigError {
    InvalidHost,
    InvalidPort(ParseIntError),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidHost => write!(f, "RELAY_HOST must be a valid IPv4 address"),
            Self::InvalidPort(error) => write!(f, "RELAY_PORT must be a valid port: {error}"),
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_local_development_values() {
        let config = Config::from_values(None, None).unwrap();
        assert_eq!(config.host, Ipv4Addr::LOCALHOST);
        assert_eq!(config.port, 3000);
    }

    #[test]
    fn rejects_invalid_port() {
        assert!(Config::from_values(None, Some("not-a-port".to_owned())).is_err());
    }
}
