# Rust Full-Stack Template

A production-grade, textbook-style full-stack example: a **Rust (Axum) backend** and a **React frontend** in two folders (`backend/` and `frontend/`), organised by feature, with strict linting, explicit error handling and no silent failures. The example domain is user accounts (auth) and personal tasks.

## Technology Stack and Features

- ⚡ [**Axum**](https://github.com/tokio-rs/axum) on [Tokio](https://tokio.rs) for the Rust backend API.
  - 🗄️ [**SQLx**](https://github.com/launchbadge/sqlx) for PostgreSQL access. Every query is checked against the real schema at compile time, with the metadata committed in `backend/.sqlx/` so CI builds without a database.
  - 📜 [**utoipa**](https://github.com/juhaku/utoipa) generates the OpenAPI document straight from the Rust code.
  - 🔍 [**validator**](https://github.com/Keats/validator) for request validation and [**tracing**](https://github.com/tokio-rs/tracing) for structured JSON logs.
  - 🧪 [**cargo-nextest**](https://nexte.st) integration tests that run against a real PostgreSQL database, one isolated database per test.
- 🚀 [**React 19**](https://react.dev) frontend with [Vite](https://vite.dev) and strict TypeScript.
  - 🎨 [Tailwind CSS](https://tailwindcss.com) v4, [shadcn/ui](https://ui.shadcn.com) on [Radix UI](https://www.radix-ui.com), all components installed, with the `login-01`, `signup-01` and `dashboard-01` blocks as the auth pages and the app layout.
  - 🧭 [TanStack Router](https://tanstack.com/router) and [TanStack Query](https://tanstack.com/query) for routing and server state.
  - 📝 [react-hook-form](https://react-hook-form.com) and [zod](https://zod.dev) for forms, with server-side field errors mapped onto the matching inputs.
  - 🔗 [openapi-typescript](https://openapi-ts.dev) and openapi-fetch give a fully typed client generated from the backend contract.
  - 🧪 [Vitest](https://vitest.dev), Testing Library and [MSW](https://mswjs.io) for component and API tests.
- 🐘 [PostgreSQL 17](https://www.postgresql.org) as the database, started with [Docker Compose](https://docs.docker.com/compose/) for development.
- 🧰 [**just**](https://just.systems) is the single command surface for both projects: `just check` runs everything CI runs.
- 🔐 Authentication with opaque server-side sessions (HttpOnly, SameSite=Lax cookie) and Argon2id password hashing. See [ADR 0001](docs/adr/0001-session-cookies-instead-of-jwt.md).
- 🧱 Feature-based layout on both sides: each feature owns its routes, logic, data access, types and tests.
- 🚨 One error model end to end: every failure is an [RFC 9457](https://www.rfc-editor.org/rfc/rfc9457) `application/problem+json` response with a stable `code` and a `request_id`. Server errors are logged exactly once with their full cause chain. See [docs/ERRORS.md](docs/ERRORS.md).
- 🛡️ Strict quality gates: clippy `pedantic` with `unwrap`, `expect`, `panic`, discarded `Result`s and `println!` denied, `unsafe` forbidden, ESLint `strictTypeChecked`, TypeScript `strict` with `noUncheckedIndexedAccess`, `cargo-deny`, `cargo-machete`, `typos` and `knip`, plus size, complexity and copy-paste limits (`jscpd`) that push you to split code by responsibility.
- 🪝 Plain git hooks (`.githooks/`) enforce gitmoji commit messages, formatting and lints, and run the same `just check` gate as the GitHub Actions CI workflow.
- 🤖 [Dependabot](https://docs.github.com/en/code-security/dependabot) opens grouped weekly update pull requests for Cargo, npm, GitHub Actions and Docker Compose, with a cooldown for fresh releases.
- ✅ Graceful shutdown on SIGTERM and Ctrl-C, liveness and readiness probes, request timeouts, body size limits and a panic-catching layer.

### What the app does

- Register, log in, log out and fetch the current user.
- Create, list (keyset pagination), read, update and delete tasks.
- Tasks are private to their owner. Another user's task looks like a 404, never a 403.
- Updates carry a `version`. A stale version returns `409 task.version_conflict` instead of silently overwriting.

## How To Use It

### Prerequisites

Install these once per machine. The commands below are for Ubuntu; on other systems use the linked installers.

1. **System packages** (a C linker and OpenSSL headers that some Cargo tools need):

   ```bash
   sudo apt update
   sudo apt install -y build-essential pkg-config libssl-dev curl git
   ```

2. **[Rust](https://rustup.rs)** (installs `rustc`, `cargo`, `rustfmt` and `clippy`). The version is pinned in `backend/rust-toolchain.toml`, so `rustup` fetches it automatically on the first build:

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
   . "$HOME/.cargo/env"
   ```

3. **Cargo tools** used by the quality gates (compiled from source, this takes a few minutes):

   ```bash
   cargo install --locked just cargo-nextest cargo-deny cargo-machete typos-cli
   cargo install --locked sqlx-cli --no-default-features --features rustls,postgres
   ```

4. **[Node.js](https://nodejs.org) 22 or newer and [pnpm](https://pnpm.io) 12.** Recent Node releases no longer ship `corepack`, so install pnpm with npm:

   ```bash
   npm install -g pnpm@12.23.0
   ```

5. **[Docker](https://docs.docker.com/engine/install/ubuntu/) with Compose**, for PostgreSQL. To run it without `sudo`, add yourself to the `docker` group and log in again:

   ```bash
   sudo usermod -aG docker "$USER"
   ```

Check everything is available:

```bash
cargo --version && just --version && sqlx --version && cargo nextest --version && cargo deny --version && cargo machete --version && typos --version && node --version && pnpm --version && docker compose version
```

### Run it

```bash
cp .env.example .env
just setup
just db-up db-migrate
just dev
```

- Web app: <http://localhost:5173> (proxies `/api` to the backend)
- API: <http://127.0.0.1:3000>
- Health checks: `GET /healthz` (liveness) and `GET /readyz` (checks the database)

### Run the full quality gate

```bash
just check
```

This is exactly what CI and the pre-push hook run: format check, comment and spelling checks, lint, tests, production builds, dependency policy, SQL metadata and generated-file freshness, for both Rust and the web app.

## Configure

All configuration comes from environment variables, copied from `.env.example` into `.env`. Every variable is validated at startup, and a bad value aborts the process with a message naming the variable.

| Variable                | Default                                 | Meaning                                         |
| ----------------------- | --------------------------------------- | ----------------------------------------------- |
| `DATABASE_URL`          | `postgres://app:app@localhost:5432/app` | PostgreSQL connection string                    |
| `API_BIND_ADDR`         | `127.0.0.1:3000`                        | Address the API listens on                      |
| `API_ALLOWED_ORIGIN`    | `http://localhost:5173`                 | The single origin allowed by CORS               |
| `API_COOKIE_SECURE`     | `false`                                 | Set to `true` behind HTTPS in production        |
| `API_SESSION_TTL_HOURS` | `168`                                   | Session lifetime                                |
| `ADMIN_EMAIL`           | required                                | Email of the first admin, created at startup    |
| `ADMIN_PASSWORD`        | required                                | Password of the first admin (12-128 characters) |
| `RUST_LOG`              | `info,api=debug,sqlx=warn`              | Log filter                                      |
| `SQLX_OFFLINE`          | `false`                                 | `true` uses `.sqlx/` instead of a live database |

## Development Workflow

| Command             | When to run it                                                               |
| ------------------- | ---------------------------------------------------------------------------- |
| `just`              | List every recipe                                                            |
| `just setup`        | Once after cloning: install web dependencies and enable the git hooks        |
| `just dev`          | Start the API and the web app together                                       |
| `just check`        | Full gate: format, lint, test, build, dependency policy, generated files     |
| `just format`       | Rewrite Rust and web code into the canonical format                          |
| `just db-up`        | Start PostgreSQL in Docker                                                   |
| `just db-migrate`   | Apply migrations from `backend/migrations`                                   |
| `just sqlx-prepare` | Refresh `backend/.sqlx/` after changing any SQL query                        |
| `just gen-api`      | Regenerate `openapi.json` and TypeScript types after changing DTOs or routes |

The API contract has a single source of truth: the Rust code. Change a DTO or a route, regenerate the types, and the TypeScript compiler then points at every frontend call that no longer matches.

## Git Workflow

`just setup` enables the hooks in `.githooks/`:

- `commit-msg`: the subject must be `<gitmoji> <Capitalised imperative sentence>`, at most 72 characters, no trailing period. Example: `✨ Add task search`. This keeps history machine-readable for changelog generation.
- `pre-commit`: fails on unformatted code, comments in source, oversized files, typos and lint errors. It never reformats silently: run `just format`.
- `pre-push`: runs the full `just check`.

## Documentation

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): the guided tour. What every file and folder is for, how a request flows, and how features are layered.
- [docs/ERRORS.md](docs/ERRORS.md): the error policy and the catalogue of error codes.
- [docs/adr/](docs/adr): why each major decision was made.
