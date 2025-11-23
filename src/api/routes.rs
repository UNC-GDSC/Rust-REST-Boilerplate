use axum::{
    middleware,
    routing::{delete, get, post, put},
    Router,
};

use crate::{
    api::handlers,
    middleware::AuthMiddleware,
    AppState,
};

pub fn create_routes(state: AppState) -> Router {
    let health_routes = Router::new()
        .route("/health", get(handlers::health_check))
        .route("/ready", get(handlers::readiness_check))
        .route("/live", get(handlers::liveness_check));

    let auth_routes = Router::new()
        .route("/register", post(handlers::register))
        .route("/login", post(handlers::login));

    let user_routes = Router::new()
        .route("/users", get(handlers::get_users))
        .route("/users/:id", get(handlers::get_user))
        .route("/users/:id", put(handlers::update_user))
        .route("/users/:id", delete(handlers::delete_user))
        .route("/users/me", get(handlers::get_me))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            AuthMiddleware::auth,
        ));

    Router::new()
        .nest("/api/v1", auth_routes)
        .nest("/api/v1", user_routes)
        .merge(health_routes)
        .with_state(state)
}
