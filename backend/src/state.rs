use sqlx::PgPool;

use crate::repositories::account_ledger::AccountLedgerRepository;
use crate::repositories::charge_type::ChargeTypeRepository;
use crate::repositories::health::HealthRepository;

#[derive(Clone)]
pub struct AppState {
    pub health: HealthRepository,
    pub account_ledger: AccountLedgerRepository,
    pub charge_type: ChargeTypeRepository,
}

impl AppState {
    pub fn new(pool: PgPool) -> Self {
        let health = HealthRepository::new(pool.clone());
        let account_ledger = AccountLedgerRepository::new(pool.clone());
        let charge_type = ChargeTypeRepository::new(pool);
        Self {
            health,
            account_ledger,
            charge_type,
        }
    }
}