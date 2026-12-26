set dotenv-load := true

# Start Postgres, the API and the Rust web dev server.
dev:
    #!/usr/bin/env bash
    set -euo pipefail
    docker compose up -d --wait postgres
    cargo run -p guru-api -- serve &
    api_pid=$!
    trap 'kill "$api_pid" 2>/dev/null || true' EXIT
    pnpm dev

db-up:
    docker compose up -d --wait postgres

# Run all tests (needs Postgres for Rust integration tests).
test: db-up
    cargo test --workspace

lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    pnpm typecheck

# Regenerate OpenAPI spec and TS client.
gen:
    pnpm gen

create-user email name:
    cargo run -p guru-api -- create-user --email {{email}} --name "{{name}}"

# Build and deploy the API to production (docs/DEPLOY.md).
deploy:
    ./deploy/deploy.sh

# Publish an accepted Rust frontend build independently.
deploy-rust-web:
    ./deploy/deploy-rust-web.sh
