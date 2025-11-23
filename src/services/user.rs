use uuid::Uuid;

use crate::{
    api::error::{ApiError, ApiResult},
    db::UserRepository,
    models::{CreateUserRequest, LoginRequest, LoginResponse, UpdateUserRequest, User, UserResponse, PaginatedResponse},
    services::AuthService,
};

#[derive(Clone)]
pub struct UserService {
    repository: UserRepository,
    auth_service: AuthService,
}

impl UserService {
    pub fn new(repository: UserRepository, auth_service: AuthService) -> Self {
        Self {
            repository,
            auth_service,
        }
    }

    pub async fn create_user(&self, request: CreateUserRequest) -> ApiResult<UserResponse> {
        // Check if email already exists
        if self.repository.email_exists(&request.email).await? {
            return Err(ApiError::Conflict("Email already exists".to_string()));
        }

        // Hash password
        let password_hash = self.auth_service.hash_password(&request.password)?;

        // Create user
        let user = self.repository.create(&request, password_hash).await?;

        Ok(user.into())
    }

    pub async fn login(&self, request: LoginRequest) -> ApiResult<LoginResponse> {
        // Find user by email
        let user = self
            .repository
            .find_by_email(&request.email)
            .await
            .map_err(|_| ApiError::Unauthorized("Invalid credentials".to_string()))?;

        // Verify password
        if !self
            .auth_service
            .verify_password(&request.password, &user.password_hash)?
        {
            return Err(ApiError::Unauthorized("Invalid credentials".to_string()));
        }

        // Generate token
        let token = self.auth_service.generate_token(user.id)?;

        Ok(LoginResponse {
            token,
            user: user.into(),
        })
    }

    pub async fn get_user(&self, id: Uuid) -> ApiResult<UserResponse> {
        let user = self.repository.find_by_id(id).await?;
        Ok(user.into())
    }

    pub async fn get_users(&self, page: i64, per_page: i64) -> ApiResult<PaginatedResponse<UserResponse>> {
        let offset = (page - 1) * per_page;
        let users = self.repository.find_all(per_page, offset).await?;
        let total = self.repository.count().await?;
        let total_pages = (total as f64 / per_page as f64).ceil() as i64;

        Ok(PaginatedResponse {
            data: users.into_iter().map(|u| u.into()).collect(),
            total,
            page,
            per_page,
            total_pages,
        })
    }

    pub async fn update_user(&self, id: Uuid, request: UpdateUserRequest) -> ApiResult<UserResponse> {
        // Check if user exists
        self.repository.find_by_id(id).await?;

        // Check if email is being changed and if it already exists
        if let Some(email) = &request.email {
            let exists = self.repository.email_exists(email).await?;
            if exists {
                let existing_user = self.repository.find_by_email(email).await?;
                if existing_user.id != id {
                    return Err(ApiError::Conflict("Email already exists".to_string()));
                }
            }
        }

        // Update user
        let user = self.repository.update(id, &request).await?;
        Ok(user.into())
    }

    pub async fn delete_user(&self, id: Uuid) -> ApiResult<()> {
        // Check if user exists
        self.repository.find_by_id(id).await?;

        // Delete user
        self.repository.delete(id).await?;
        Ok(())
    }

    pub async fn get_current_user(&self, user_id: Uuid) -> ApiResult<User> {
        self.repository.find_by_id(user_id).await.map_err(Into::into)
    }
}
