use axum::{extract::State, Json};
use validator::Validate;

use crate::{
    api::error::ApiResult,
    models::{CreateUserRequest, LoginRequest, LoginResponse, UserResponse},
    AppState,
};

#[axum::debug_handler]
pub async fn register(
    State(state): State<AppState>,
    Json(request): Json<CreateUserRequest>,
) -> ApiResult<Json<UserResponse>> {
    // Validate request
    request.validate()?;

    let user = state.user_service.create_user(request).await?;

    Ok(Json(user))
}

#[axum::debug_handler]
pub async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> ApiResult<Json<LoginResponse>> {
    // Validate request
    request.validate()?;

    let response = state.user_service.login(request).await?;

    Ok(Json(response))
}
