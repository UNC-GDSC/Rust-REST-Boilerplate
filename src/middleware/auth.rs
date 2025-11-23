use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::{api::error::ApiError, AppState};

pub struct AuthMiddleware;

impl AuthMiddleware {
    pub async fn auth(
        State(state): State<AppState>,
        mut req: Request,
        next: Next,
    ) -> Result<Response, ApiError> {
        let auth_header = req
            .headers()
            .get("Authorization")
            .and_then(|h| h.to_str().ok())
            .ok_or_else(|| ApiError::Unauthorized("Missing authorization header".to_string()))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| ApiError::Unauthorized("Invalid authorization format".to_string()))?;

        let user_id = state.auth_service.extract_user_id(token)?;

        // Add user_id to request extensions for use in handlers
        req.extensions_mut().insert(user_id);

        Ok(next.run(req).await)
    }
}

// Extension trait to extract user ID from request
pub trait RequestExt {
    fn user_id(&self) -> Result<Uuid, ApiError>;
}

impl<T> RequestExt for axum::extract::Request<T> {
    fn user_id(&self) -> Result<Uuid, ApiError> {
        self.extensions()
            .get::<Uuid>()
            .copied()
            .ok_or_else(|| ApiError::Unauthorized("User not authenticated".to_string()))
    }
}
