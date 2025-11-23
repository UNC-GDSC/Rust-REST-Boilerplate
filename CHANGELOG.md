# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project setup with Axum web framework
- JWT-based authentication system
- User management API (CRUD operations)
- PostgreSQL database integration with SQLx
- Comprehensive error handling
- Input validation
- Structured logging with tracing
- CORS support
- Health check endpoints (liveness, readiness)
- Database migrations
- Integration tests
- Docker support with multi-stage builds
- Docker Compose configuration
- CI/CD workflow with GitHub Actions
- Comprehensive documentation (README, API docs, contributing guide)
- Development scripts for easy setup

### Features

#### Authentication & Authorization
- User registration with email validation
- Secure password hashing using Argon2
- JWT token generation and validation
- Protected routes with authentication middleware

#### API Endpoints
- `POST /api/v1/register` - User registration
- `POST /api/v1/login` - User authentication
- `GET /api/v1/users` - List users (paginated)
- `GET /api/v1/users/:id` - Get user by ID
- `GET /api/v1/users/me` - Get current user
- `PUT /api/v1/users/:id` - Update user
- `DELETE /api/v1/users/:id` - Delete user
- `GET /health` - Health check
- `GET /ready` - Readiness check
- `GET /live` - Liveness check

#### Infrastructure
- PostgreSQL database with connection pooling
- Automated database migrations
- Request ID tracking
- Structured logging
- CORS middleware
- Production-optimized Docker image

#### Development
- Hot-reload development setup
- Comprehensive test suite
- Code formatting with rustfmt
- Linting with clippy
- CI/CD pipeline

### Security
- Password hashing with Argon2
- SQL injection protection via SQLx
- CORS configuration
- Secure JWT token handling
- Environment-based configuration

## [0.1.0] - 2024-01-01

### Added
- Initial release
