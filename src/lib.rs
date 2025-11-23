pub mod api;
pub mod config;
pub mod db;
pub mod middleware;
pub mod models;
pub mod services;

use axum::extract::FromRef;
use db::{Database, UserRepository};
use services::{AuthService, UserService};

#[derive(Clone, FromRef)]
pub struct AppState {
    pub db: Database,
    pub user_service: UserService,
    pub auth_service: AuthService,
}

impl AppState {
    pub fn new(db: Database, settings: &config::Settings) -> Self {
        let auth_service = AuthService::new(settings.jwt.clone());
        let user_repository = UserRepository::new(db.pool().clone());
        let user_service = UserService::new(user_repository, auth_service.clone());

        Self {
            db,
            user_service,
            auth_service,
        }
    }
}
