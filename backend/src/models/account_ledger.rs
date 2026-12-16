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

pub struct AddAccountLedgerModel {
    pub payment_title: String,
    pub payment_description: Option<String>,
    pub amount: f64,
    pub charge_type_id: String,
} 

pub struct AccountLedgerEditModal {
    pub id: String,
    pub payment_title: Option<String>,
    pub payment_description: Option<String>,
    pub amount: Option<f64>,
    pub charge_type_id: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct AccountLedgerEditModel {
    pub id: String,
    pub payment_title: String,
    pub payment_description: Option<String>,
    pub amount: f64,
    pub charge_type: String,
}