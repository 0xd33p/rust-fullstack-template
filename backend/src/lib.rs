pub mod app;
pub mod config;
pub mod error;
pub mod extract;
pub mod features;
pub mod state;
pub mod telemetry;

use std::time::Duration;

use secrecy::ExposeSecret;
use sqlx::postgres::PgPoolOptions;

use crate::config::{Config, ConfigError};
use crate::state::AppState;
use crate::telemetry::TelemetryError;

#[derive(Debug, thiserror::Error)]
pub enum RunError {
    #[error("configuration error: {0}")]
    Config(#[from] ConfigError),
    #[error("logging setup failed: {0}")]
    Telemetry(#[from] TelemetryError),
    #[error("cannot connect to the database: {0}")]
    Database(#[source] sqlx::Error),
    #[error("database migration failed: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
    #[error("first admin account: {0}")]
    AdminBootstrap(#[from] features::auth::BootstrapError),
    #[error("cannot bind {addr}: {source}")]
    Bind {
        addr: std::net::SocketAddr,
        #[source]
        source: std::io::Error,
    },
    #[error("server error: {0}")]
    Serve(#[source] std::io::Error),
    #[error("cannot install shutdown signal handler: {0}")]
    Signal(#[source] std::io::Error),
}

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

pub async fn run() -> Result<(), RunError> {
    telemetry::init()?;
    let config = Config::from_env()?;
    let pool = connect_database(&config).await?;
    ensure_first_admin(&pool, &config).await?;
    let listener = bind(&config).await?;

    let result = serve(listener, AppState::new(pool.clone(), config)).await;

    pool.close().await;
    tracing::info!("shutdown complete");
    result
}

async fn connect_database(config: &Config) -> Result<sqlx::PgPool, RunError> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(config.database_url.expose_secret())
        .await
        .map_err(RunError::Database)?;
    MIGRATOR.run(&pool).await?;
    Ok(pool)
}

async fn ensure_first_admin(pool: &sqlx::PgPool, config: &Config) -> Result<(), RunError> {
    let password = config.admin_password.expose_secret().to_owned();
    let outcome = features::auth::ensure_admin(pool, &config.admin_email, password).await?;
    let state = match outcome {
        features::auth::Bootstrapped::Created => "created",
        features::auth::Bootstrapped::AlreadyPresent => "already present",
    };
    tracing::info!(email = %config.admin_email, state, "first admin account checked");
    Ok(())
}

async fn bind(config: &Config) -> Result<tokio::net::TcpListener, RunError> {
    let listener = tokio::net::TcpListener::bind(config.bind_addr)
        .await
        .map_err(|source| RunError::Bind {
            addr: config.bind_addr,
            source,
        })?;
    tracing::info!(addr = %config.bind_addr, "api listening");
    Ok(listener)
}

async fn serve(listener: tokio::net::TcpListener, state: AppState) -> Result<(), RunError> {
    axum::serve(listener, app::router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(RunError::Serve)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %e, "cannot listen for Ctrl-C; relying on SIGTERM only");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(e) => {
                tracing::error!(error = %e, "cannot listen for SIGTERM; relying on Ctrl-C only");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received, draining");
}
