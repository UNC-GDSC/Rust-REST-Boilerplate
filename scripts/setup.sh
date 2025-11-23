#!/bin/bash
set -e

echo "🚀 Setting up Rust REST API project..."

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust is not installed. Please install Rust from https://rustup.rs/"
    exit 1
fi

echo "✅ Rust is installed"

# Check if Docker is installed
if ! command -v docker &> /dev/null; then
    echo "⚠️  Docker is not installed. You'll need Docker to run PostgreSQL."
    echo "   You can install it from https://www.docker.com/"
else
    echo "✅ Docker is installed"
fi

# Install sqlx-cli if not already installed
if ! command -v sqlx &> /dev/null; then
    echo "📦 Installing sqlx-cli..."
    cargo install sqlx-cli --no-default-features --features postgres
else
    echo "✅ sqlx-cli is already installed"
fi

# Create .env file if it doesn't exist
if [ ! -f .env ]; then
    echo "📝 Creating .env file from .env.example..."
    cp .env.example .env
    echo "⚠️  Please update .env with your configuration!"
else
    echo "✅ .env file already exists"
fi

# Start PostgreSQL if Docker is available
if command -v docker &> /dev/null; then
    echo "🐘 Starting PostgreSQL container..."
    docker run -d \
        --name rust-api-postgres \
        -e POSTGRES_USER=postgres \
        -e POSTGRES_PASSWORD=postgres \
        -e POSTGRES_DB=rust_api \
        -p 5432:5432 \
        postgres:16-alpine || echo "⚠️  PostgreSQL container might already be running"

    echo "⏳ Waiting for PostgreSQL to be ready..."
    sleep 5
else
    echo "⚠️  Skipping PostgreSQL setup (Docker not available)"
fi

# Run migrations
echo "🗃️  Running database migrations..."
sqlx migrate run || echo "⚠️  Migration failed. Make sure PostgreSQL is running!"

echo ""
echo "✨ Setup complete! You can now run the application with:"
echo "   cargo run"
echo ""
echo "📚 For more information, see README.md"
