use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::models::charge_type::{AddChargeTypeModel, EditChargeTypeInput};
use crate::state::AppState;

pub async fn get_charge_types(State(state): State<AppState>) -> Response {
    match state.charge_type.get_charge_types().await {
        Ok(rows) => (StatusCode::OK, Json(rows)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn get_charge_type(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.charge_type.get_charge_type(&id).await {
        Ok(Some(row)) => (StatusCode::OK, Json(row)).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn add_charge_type(
    State(state): State<AppState>,
    Json(body): Json<AddChargeTypeModel>,
) -> Response {
    match state.charge_type.add_charge_type(&body).await {
        Ok(row) => (StatusCode::OK, Json(row)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn edit_charge_types(
    State(state): State<AppState>,
    Json(body): Json<Vec<EditChargeTypeInput>>,
) -> Response {
    match state.charge_type.edit_charge_types(&body).await {
        Ok(rows) => (StatusCode::OK, Json(rows)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn delete_charge_types(
    State(state): State<AppState>,
    Json(ids): Json<Vec<String>>,
) -> Response {
    match state.charge_type.delete_charge_types(&ids).await {
        Ok(deleted_ids) => (StatusCode::OK, Json(deleted_ids)).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}