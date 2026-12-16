use sqlx::PgPool;

use crate::services::health::HealthService;

#[derive(Clone)]
pub struct AppState {
    pub health: HealthService,
}

impl AppState {
    pub fn new(pool: PgPool) -> Self {
        Self {
            health: HealthService::new(pool),
        }
    }
}