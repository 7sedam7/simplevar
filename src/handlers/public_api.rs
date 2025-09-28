use axum::extract::{Path, State};
use axum::{http::StatusCode, response::IntoResponse};

use crate::AppState;

pub async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}

pub async fn create_empty_var(State(state): State<AppState>) -> impl IntoResponse {
    let var_name = state.var_store.create_var(String::new());
    (StatusCode::OK, var_name.to_string())
}

pub async fn create_var(
    State(state): State<AppState>,
    Path(initial_value): Path<String>,
) -> impl IntoResponse {
    let var_name = state.var_store.create_var(initial_value);
    (StatusCode::OK, var_name.to_string())
}

pub async fn get_var(
    State(state): State<AppState>,
    Path(var_name): Path<String>,
) -> impl IntoResponse {
    match state.var_store.get_var(var_name) {
        Some(value) => (StatusCode::OK, value),
        None => (StatusCode::NOT_FOUND, "".to_string()),
    }
}

pub async fn set_var(
    State(state): State<AppState>,
    Path((var_name, var_value)): Path<(String, String)>,
) -> impl IntoResponse {
    if state.var_store.set_var(var_name, var_value) {
        (StatusCode::OK, "Variable updated".to_string())
    } else {
        (StatusCode::NOT_FOUND, "Variable not found".to_string())
    }
}
