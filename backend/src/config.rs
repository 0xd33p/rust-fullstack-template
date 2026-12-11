use std::net::SocketAddr;
use std::str::FromStr;

use axum::http::HeaderValue;
use secrecy::SecretString;
use time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("environment variable `{var}` is required but not set")]
    Missing { var: &'static str },
    #[error("environment variable `{var}` is invalid: {reason}")]
    Invalid { var: &'static str, reason: String },
}

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: SecretString,
    pub bind_addr: SocketAddr,
    pub allowed_origin: HeaderValue,
    pub cookie_secure: bool,
    pub session_ttl: Duration,
    pub admin_email: String,
    pub admin_password: SecretString,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let database_url = SecretString::from(required("DATABASE_URL")?);
        let bind_addr = parse("API_BIND_ADDR", "127.0.0.1:3000")?;
        let origin_raw = optional("API_ALLOWED_ORIGIN", "http://localhost:5173");
        let allowed_origin =
            HeaderValue::from_str(&origin_raw).map_err(|e| ConfigError::Invalid {
                var: "API_ALLOWED_ORIGIN",
                reason: format!("`{origin_raw}` is not a valid header value: {e}"),
            })?;
        let cookie_secure = parse("API_COOKIE_SECURE", "true")?;
        let ttl_hours: i64 = parse("API_SESSION_TTL_HOURS", "168")?;
        if !(1..=24 * 90).contains(&ttl_hours) {
            return Err(ConfigError::Invalid {
                var: "API_SESSION_TTL_HOURS",
                reason: format!("`{ttl_hours}` must be between 1 and 2160"),
            });
        }
        let admin_email = admin_email()?;
        let admin_password = admin_password()?;
        Ok(Self {
            database_url,
            bind_addr,
            allowed_origin,
            cookie_secure,
            session_ttl: Duration::hours(ttl_hours),
            admin_email,
            admin_password,
        })
    }
}

fn admin_email() -> Result<String, ConfigError> {
    let email = required("ADMIN_EMAIL")?.trim().to_lowercase();
    let valid = (3..=254).contains(&email.len())
        && email
            .split_once('@')
            .is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'));
    if valid {
        Ok(email)
    } else {
        Err(ConfigError::Invalid {
            var: "ADMIN_EMAIL",
            reason: format!("`{email}` is not a valid email address"),
        })
    }
}

fn admin_password() -> Result<SecretString, ConfigError> {
    let password = required("ADMIN_PASSWORD")?;
    if (12..=128).contains(&password.chars().count()) {
        Ok(SecretString::from(password))
    } else {
        Err(ConfigError::Invalid {
            var: "ADMIN_PASSWORD",
            reason: "must be between 12 and 128 characters".to_owned(),
        })
    }
}

fn required(var: &'static str) -> Result<String, ConfigError> {
    match std::env::var(var) {
        Ok(v) if !v.trim().is_empty() => Ok(v),
        Ok(_) => Err(ConfigError::Invalid {
            var,
            reason: "value is empty".to_owned(),
        }),
        Err(std::env::VarError::NotPresent) => Err(ConfigError::Missing { var }),
        Err(std::env::VarError::NotUnicode(_)) => Err(ConfigError::Invalid {
            var,
            reason: "value is not valid UTF-8".to_owned(),
        }),
    }
}

fn optional(var: &'static str, default: &str) -> String {
    std::env::var(var).unwrap_or_else(|_| default.to_owned())
}

fn parse<T>(var: &'static str, default: &str) -> Result<T, ConfigError>
where
    T: FromStr,
    T::Err: std::fmt::Display,
{
    let raw = optional(var, default);
    raw.parse::<T>().map_err(|e| ConfigError::Invalid {
        var,
        reason: format!("`{raw}` could not be parsed: {e}"),
    })
}
