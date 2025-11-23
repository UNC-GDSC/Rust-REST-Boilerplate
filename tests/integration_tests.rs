use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{json, Value};
use tower::ServiceExt;

use rust_rest_api::{
    api::routes::create_routes,
    config::Settings,
    db::Database,
    AppState,
};

async fn setup_test_app() -> axum::Router {
    dotenvy::dotenv().ok();

    let settings = Settings::new().expect("Failed to load test configuration");
    let db = Database::new(&settings)
        .await
        .expect("Failed to connect to database");

    db.run_migrations()
        .await
        .expect("Failed to run migrations");

    let state = AppState::new(db, &settings);
    create_routes(state)
}

async fn make_request(app: &axum::Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut request_builder = Request::builder().method(method).uri(uri);

    if body.is_some() {
        request_builder = request_builder.header("content-type", "application/json");
    }

    let request = if let Some(body) = body {
        request_builder
            .body(Body::from(serde_json::to_string(&body).unwrap()))
            .unwrap()
    } else {
        request_builder.body(Body::empty()).unwrap()
    };

    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let json: Value = if body.is_empty() {
        json!(null)
    } else {
        serde_json::from_slice(&body).unwrap_or(json!(null))
    };

    (status, json)
}

#[tokio::test]
async fn test_health_check() {
    let app = setup_test_app().await;

    let (status, body) = make_request(&app, "GET", "/health", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "healthy");
}

#[tokio::test]
async fn test_user_registration_and_login() {
    let app = setup_test_app().await;

    // Register a new user
    let register_payload = json!({
        "email": "test@example.com",
        "username": "testuser",
        "password": "password123"
    });

    let (status, body) = make_request(&app, "POST", "/api/v1/register", Some(register_payload)).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["email"], "test@example.com");
    assert_eq!(body["username"], "testuser");
    assert!(body["id"].is_string());

    // Login with the registered user
    let login_payload = json!({
        "email": "test@example.com",
        "password": "password123"
    });

    let (status, body) = make_request(&app, "POST", "/api/v1/login", Some(login_payload)).await;

    assert_eq!(status, StatusCode::OK);
    assert!(body["token"].is_string());
    assert_eq!(body["user"]["email"], "test@example.com");
}

#[tokio::test]
async fn test_user_registration_validation() {
    let app = setup_test_app().await;

    // Test with invalid email
    let invalid_email_payload = json!({
        "email": "invalid-email",
        "username": "testuser",
        "password": "password123"
    });

    let (status, _body) = make_request(&app, "POST", "/api/v1/register", Some(invalid_email_payload)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Test with short password
    let short_password_payload = json!({
        "email": "test@example.com",
        "username": "testuser",
        "password": "short"
    });

    let (status, _body) = make_request(&app, "POST", "/api/v1/register", Some(short_password_payload)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_protected_routes_require_auth() {
    let app = setup_test_app().await;

    // Try to access protected route without token
    let (status, _body) = make_request(&app, "GET", "/api/v1/users", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
