set dotenv-load := true
set shell := ["bash", "-euo", "pipefail", "-c"]

prettier := "frontend/node_modules/.bin/prettier"
jscpd := "frontend/node_modules/.bin/jscpd"

default:
    @just --list --unsorted

# First-time setup: install web dependencies and enable the repo's git hooks.
setup:
    cd frontend && pnpm install --frozen-lockfile
    git config core.hooksPath .githooks

# Start PostgreSQL in Docker and wait until it is healthy.
db-up:
    docker compose up -d --wait db

# Stop PostgreSQL (keeps the data volume).
db-down:
    docker compose down

# Apply database migrations.
db-migrate:
    cd backend && sqlx migrate run

# Run the API (needs `just db-up db-migrate`).
dev-api:
    cd backend && cargo run

# Run the web app (proxies /api to the API).
dev-web:
    cd frontend && pnpm dev

# Run API and web app together; Ctrl-C stops both.
dev:
    trap 'kill 0' EXIT; just dev-api & just dev-web & wait

# Rewrite every file into the canonical format.
format:
    cd backend && cargo fmt
    {{prettier}} --write .

# Fail if any file is not in the canonical format.
format-check:
    cd backend && cargo fmt -- --check
    {{prettier}} --check .

# Fail if a source file contains a comment (see AGENTS.md).
lint-comments:
    scripts/check-no-comments.sh

# Fail if a Rust file outgrows the size limit (TypeScript is limited by ESLint).
lint-size:
    scripts/check-file-size.sh

# Fail on copy-pasted or structurally near-identical code (tests, generated files excluded).
lint-duplication:
    {{jscpd}} --no-colors --exit-code 1 --ignore-identifiers=consistent --similarity=0.9 \
        --min-lines 10 --min-tokens 70 \
        --ignore "**/schema.d.ts,**/*.test.ts,**/*.test.tsx,**/tests/**,**/tests.rs,**/dto.rs,**/migrations/**,**/shared/ui/**,**/shared/hooks/use-mobile.ts,**/shared/hooks/use-highlighted-code.ts,**/shared/lib/highlighter.tsx,**/shared/lib/utils.ts,**/*.css,**/features/auth/components/*-form.tsx,**/node_modules/**,**/target/**" \
        backend/src frontend/src

# Fail on misspellings anywhere in the repo.
lint-typos:
    typos

backend-lint:
    cd backend && cargo clippy --all-targets -- -D warnings

backend-test:
    cd backend && cargo nextest run

backend-build:
    cd backend && SQLX_OFFLINE=true cargo build --release

# cargo-deny (licenses, advisories, bans) and cargo-machete (unused dependencies).
backend-extras:
    cd backend && cargo deny check && cargo machete

# Refresh backend/.sqlx after changing any SQL query.
sqlx-prepare:
    cd backend && cargo sqlx prepare

# Fail if backend/.sqlx is stale.
sqlx-check:
    cd backend && cargo sqlx prepare --check

frontend-lint:
    cd frontend && pnpm lint && pnpm typecheck && pnpm knip

frontend-test:
    cd frontend && pnpm test

frontend-build:
    cd frontend && pnpm build

# Regenerate the OpenAPI document and TypeScript types from the Rust code.
gen-api:
    cd backend && SQLX_OFFLINE=true cargo run --quiet -- openapi > ../frontend/openapi.json.tmp
    mv frontend/openapi.json.tmp frontend/openapi.json
    cd frontend && pnpm generate:types

# Fail if the committed OpenAPI document or generated types are stale.
gen-api-check: gen-api
    git diff --exit-code -- frontend/openapi.json frontend/src/shared/api/schema.d.ts

# Everything CI runs. Needs a migrated database (just db-up db-migrate).
check: format-check lint-comments lint-size lint-duplication lint-typos backend-lint backend-test backend-build backend-extras sqlx-check frontend-lint frontend-test frontend-build gen-api-check

# Validate a commit message file the way the commit-msg hook does.
commit-msg-check file:
    scripts/check-commit-msg.sh {{file}}

shadcn-add *components:
    scripts/shadcn-add.sh {{components}}
