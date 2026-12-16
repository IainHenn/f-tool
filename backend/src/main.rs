mod config;
mod controllers;
mod db;
mod models;
mod repositories;
mod state;

use axum::routing::{get, patch, post};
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

    let charge_types = Router::new()
        .route(
            "/charge-types",
            get(controllers::charge_type::get_charge_types)
                .post(controllers::charge_type::add_charge_type),
        )
        .route(
            "/charge-types/batch",
            patch(controllers::charge_type::edit_charge_types)
                .delete(controllers::charge_type::delete_charge_types),
        )
        .route(
            "/charge-types/:id",
            get(controllers::charge_type::get_charge_type),
        );

    let charges = Router::new()
        .route(
            "/charges",
            get(controllers::account_ledger::get_charges)
                .post(controllers::account_ledger::add_charge)
                .patch(controllers::account_ledger::edit_charge),
        )
        .route(
            "/charges/batch",
            post(controllers::account_ledger::add_charges)
                .patch(controllers::account_ledger::edit_charges)
                .delete(controllers::account_ledger::delete_charges),
        )
        .route(
            "/charges/:id",
            get(controllers::account_ledger::get_charge)
                .delete(controllers::account_ledger::delete_charge),
        );

    let app = Router::new()
        .route("/health", get(controllers::health::health_check))
        .merge(charge_types)
        .merge(charges)
        .with_state(AppState::new(pool));

    let listener = tokio::net::TcpListener::bind(&config.http_bind).await?;
    tracing::info!("axum listening on http://{}", config.http_bind);

    axum::serve(listener, app).await?;
    Ok(())
}