use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct ChargeTypeModel {
    pub id: String,
    pub charge_type: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddChargeTypeModel {
    pub charge_type: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EditChargeTypeInput {
    pub id: String,
    pub charge_type: Option<String>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct EditChargeTypeOutput {
    pub id: String,
    pub charge_type: String,
}