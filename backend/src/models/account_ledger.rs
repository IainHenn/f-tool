use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct AccountLedgerModel {
    pub id: String,
    pub payment_title: String,
    pub payment_description: Option<String>,
    pub amount: f64,
    pub date_created: String,
    pub date_updated: String,
    pub charge_type: String,
}

pub struct AccountLedgerEditModal {
    pub payment_title: String,
    pub payment_description: Option<String>,
    pub amount: f64,
    pub charge_type: String,
}