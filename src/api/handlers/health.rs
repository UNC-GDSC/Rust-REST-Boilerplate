use axum::{extract::State, http::StatusCode, Json};
use serde_json::{json, Value};

use crate::{api::error::ApiResult, AppState};

#[axum::debug_handler]
pub async fn health_check() -> ApiResult<Json<Value>> {
    Ok(Json(json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339(),
    })))
}

#[axum::debug_handler]
pub async fn readiness_check(State(state): State<AppState>) -> ApiResult<StatusCode> {
    // Check database connectivity
    state
        .db
        .health_check()
        .await
        .map_err(|e| crate::api::error::ApiError::ServiceUnavailable(format!("Database unhealthy: {}", e)))?;

    Ok(StatusCode::OK)
}

#[axum::debug_handler]
pub async fn liveness_check() -> ApiResult<StatusCode> {
    Ok(StatusCode::OK)
}
