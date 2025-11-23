#!/bin/bash
set -e

echo "🚀 Starting development environment..."

# Start PostgreSQL if not running
if ! docker ps | grep -q rust-api-postgres; then
    echo "🐘 Starting PostgreSQL..."
    docker start rust-api-postgres 2>/dev/null || \
    docker run -d \
        --name rust-api-postgres \
        -e POSTGRES_USER=postgres \
        -e POSTGRES_PASSWORD=postgres \
        -e POSTGRES_DB=rust_api \
        -p 5432:5432 \
        postgres:16-alpine

    echo "⏳ Waiting for PostgreSQL..."
    sleep 3
fi

# Run migrations
echo "🗃️  Running migrations..."
sqlx migrate run

# Start the application
echo "🎯 Starting application..."
cargo run
