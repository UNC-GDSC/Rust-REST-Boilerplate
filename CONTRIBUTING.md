# Contributing to Rust REST API

Thank you for your interest in contributing! This document provides guidelines and instructions for contributing to this project.

## Code of Conduct

Be respectful, inclusive, and considerate in all interactions.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/yourusername/rust-rest-api.git`
3. Create a new branch: `git checkout -b feature/your-feature-name`
4. Set up the development environment: `./scripts/setup.sh`

## Development Workflow

### Prerequisites

- Rust 1.75 or later
- PostgreSQL 14 or later
- Docker (optional, but recommended)

### Running Locally

```bash
# Start the development environment
./scripts/dev.sh

# Or manually:
docker-compose up -d postgres
sqlx migrate run
cargo run
```

### Running Tests

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

### Code Quality

Before submitting a pull request, ensure your code passes all checks:

```bash
# Format code
cargo fmt

# Run linter
cargo clippy -- -D warnings

# Run all checks
make check
```

## Coding Standards

### Rust Style Guide

- Follow the official [Rust Style Guide](https://doc.rust-lang.org/1.0.0/style/)
- Use `cargo fmt` to format code
- Use `cargo clippy` to catch common mistakes

### Best Practices

1. **Error Handling**: Use the custom `ApiError` type for all error handling
2. **Validation**: Always validate input using the `validator` crate
3. **Security**: Never commit sensitive data (passwords, tokens, etc.)
4. **Testing**: Write tests for new features and bug fixes
5. **Documentation**: Document public APIs and complex logic

### Code Structure

```
src/
├── api/           # API layer (handlers, routes, errors)
├── config/        # Configuration management
├── db/            # Database layer (repositories)
├── middleware/    # Custom middleware
├── models/        # Data models and DTOs
├── services/      # Business logic
└── lib.rs/main.rs # Application entry points
```

## Commit Guidelines

### Commit Message Format

```
<type>(<scope>): <subject>

<body>

<footer>
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

**Example:**
```
feat(auth): add password reset functionality

Implement password reset flow with email verification.
- Add reset token generation
- Create email service
- Add reset endpoints

Closes #123
```

## Pull Request Process

1. **Update Documentation**: Update README.md and API.md if needed
2. **Add Tests**: Ensure new features have adequate test coverage
3. **Pass CI**: All CI checks must pass
4. **Update Changelog**: Add entry to CHANGELOG.md (if exists)
5. **Request Review**: Request review from maintainers

### PR Title Format

Use the same format as commit messages:
```
feat(auth): add OAuth2 support
```

### PR Description Template

```markdown
## Description
Brief description of changes

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation update

## Testing
Description of testing performed

## Checklist
- [ ] Code follows style guidelines
- [ ] Self-review completed
- [ ] Comments added for complex code
- [ ] Documentation updated
- [ ] Tests added/updated
- [ ] All tests passing
- [ ] No new warnings
```

## Adding New Features

### Adding a New API Endpoint

1. Create model in `src/models/`
2. Create repository in `src/db/`
3. Create service in `src/services/`
4. Create handler in `src/api/handlers/`
5. Add route in `src/api/routes.rs`
6. Add migration if needed
7. Write tests
8. Update API documentation

### Adding a Database Migration

```bash
# Create a new migration
sqlx migrate add <migration_name>

# Edit the migration file in migrations/
# Run the migration
sqlx migrate run
```

## Project-Specific Guidelines

### Database Queries

- Use SQLx compile-time checked queries
- Always use parameterized queries (never string concatenation)
- Add appropriate indexes for performance

### Authentication

- Never log passwords or tokens
- Use Argon2 for password hashing
- JWT tokens should have reasonable expiration times

### API Design

- Follow RESTful conventions
- Use appropriate HTTP status codes
- Return consistent error responses
- Use pagination for list endpoints

### Performance

- Use database connection pooling
- Avoid N+1 queries
- Use async/await properly
- Profile before optimizing

## Getting Help

- Open an issue for bugs or feature requests
- Join discussions in GitHub Discussions
- Check existing issues and PRs

## License

By contributing, you agree that your contributions will be licensed under the project's MIT License.
