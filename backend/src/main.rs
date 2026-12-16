mod config;
mod controllers;
mod db;
mod models;
mod repositories;
mod services;
mod state;

use axum::routing::get;
use axum::Router;
use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::state::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let config = Config::from_env();
    let pool = db::pool(&config).await?;
    db::migrate(&pool).await?;

    let app = Router::new()
        .route("/health", get(controllers::health::health_check))
        .with_state(AppState::new(pool));

    let listener = tokio::net::TcpListener::bind(&config.http_bind).await?;
    tracing::info!("axum listening on http://{}", config.http_bind);

    axum::serve(listener, app).await?;
    Ok(())
}