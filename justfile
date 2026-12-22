set dotenv-load := true

# Start Postgres, the API and the web dev server.
dev:
    docker compose up -d --wait postgres
    (cargo run -p guru-api -- serve &) ; pnpm --filter @guru/web dev

db-up:
    docker compose up -d --wait postgres

# Run all tests (needs Postgres for Rust integration tests).
test: db-up
    cargo test --workspace
    pnpm test

lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    pnpm lint
    pnpm typecheck

# Regenerate OpenAPI spec and TS client.
gen:
    pnpm gen

create-user email name:
    cargo run -p guru-api -- create-user --email {{email}} --name "{{name}}"

# Build and deploy to production (docs/DEPLOY.md).
deploy:
    ./deploy/deploy.sh

# Publish an accepted Rust frontend build independently.
deploy-rust-web:
    ./deploy/deploy-rust-web.sh
