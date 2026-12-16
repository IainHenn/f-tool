use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::models::{AccountLedgerEditModalInput, AccountLedgerModel, AddAccountLedgerModel};
use crate::state::AppState;

// Singular routes
pub async fn get_charge(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let mut charges = match state.account_ledger.get_charge(&id).await {
        Ok(rows) => rows,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let Some(charge) = charges.pop() else {
        return StatusCode::NOT_FOUND.into_response();
    };

    (StatusCode::OK, Json(charge)).into_response()
}

pub async fn add_charge(State(state): State<AppState>,
Json(body): Json<AddAccountLedgerModel>,   // body extractor must be last
) -> impl IntoResponse {
    let new_charge: AccountLedgerModel = match state.account_ledger.add_charge(&body).await {
        Ok(row) => row,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response()
    };

    (StatusCode::OK, Json(new_charge)).into_response()
}

pub async fn delete_charge(State(state): State<AppState>,
Path(id): Path<String>,
) -> impl IntoResponse {
    let deleted_id: String = match state.account_ledger.delete_charge(&id).await {
        Ok(row) => row,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response()
    };

    (StatusCode::OK, Json(deleted_id)).into_response()
}

pub async fn edit_charge(
    State(state): State<AppState>,
    Json(body): Json<AccountLedgerEditModalInput>,
) -> Response {
    match state.account_ledger.edit_charge(&body).await {
        Ok(edited_charge) => (StatusCode::OK, Json(edited_charge)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}


// Batch routes
pub async fn get_charges(State(state): State<AppState>) -> Response {
    match state.account_ledger.get_charges().await {
        Ok(charges) => (StatusCode::OK, Json(charges)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn add_charges(
    State(state): State<AppState>,
    Json(body): Json<Vec<AddAccountLedgerModel>>,
) -> Response {
    match state.account_ledger.batch_add_charge(&body).await {
        Ok(ok) => (StatusCode::OK, Json(ok)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn delete_charges(
    State(state): State<AppState>,
    Json(ids): Json<Vec<String>>,
) -> Response {
    match state.account_ledger.batch_delete_charge(&ids).await {
        Ok(deleted_ids) => (StatusCode::OK, Json(deleted_ids)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn edit_charges(
    State(state): State<AppState>,
    Json(body): Json<Vec<AccountLedgerEditModalInput>>,
) -> Response {
    match state.account_ledger.batch_edit_charge(&body).await {
        Ok(updated) => (StatusCode::OK, Json(updated)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}