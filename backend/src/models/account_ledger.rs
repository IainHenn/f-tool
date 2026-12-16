use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct AccountLedgerModel {
    pub id: String,
    pub payment_title: String,
    pub payment_description: Option<String>,
    pub amount: f64,
    pub date_created: String,
    pub date_updated: String,
    pub charge_type: String,
}

#[derive(Debug, Clone, Deserialize, FromRow, Serialize)]
pub struct AddAccountLedgerModel {
    pub payment_title: String,
    pub payment_description: Option<String>,
    pub amount: f64,
    pub charge_type_id: String,
} 


#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AccountLedgerEditModalInput {
    pub id: String,
    pub payment_title: Option<String>,
    pub payment_description: Option<String>,
    pub amount: Option<f64>,
    pub charge_type_id: Option<String>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct AccountLedgerEditModelOutput {
    pub id: String,
    pub payment_title: String,
    pub payment_description: Option<String>,
    pub amount: f64,
    pub charge_type: String,
}