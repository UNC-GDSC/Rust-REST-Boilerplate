.PHONY: help build test run docker-build docker-up docker-down clean migrate-up migrate-down

help: ## Show this help message
	@echo 'Usage: make [target]'
	@echo ''
	@echo 'Available targets:'
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / {printf "  %-20s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

build: ## Build the project
	cargo build --release

test: ## Run tests
	cargo test

run: ## Run the application
	cargo run

dev: ## Run in development mode with auto-reload
	cargo watch -x run

docker-build: ## Build Docker image
	docker build -t rust-rest-api .

docker-up: ## Start Docker Compose services
	docker-compose up -d

docker-down: ## Stop Docker Compose services
	docker-compose down

docker-logs: ## View Docker logs
	docker-compose logs -f

migrate-up: ## Run database migrations
	sqlx migrate run

migrate-down: ## Revert last migration
	sqlx migrate revert

clean: ## Clean build artifacts
	cargo clean
	docker-compose down -v

fmt: ## Format code
	cargo fmt

lint: ## Run clippy
	cargo clippy -- -D warnings

check: ## Run all checks (fmt, clippy, test)
	cargo fmt --check
	cargo clippy -- -D warnings
	cargo test
