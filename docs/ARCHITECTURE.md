# Architecture

This guide is a tour of the repository for someone who has never seen it. Read it top to bottom once, then use it as a map: every folder and every important file is listed with the job it does.

## 1. The big picture

The repository is a **monorepo** with three kinds of workspace members:

| Member               | Language   | Role                                                                    |
| -------------------- | ---------- | ----------------------------------------------------------------------- |
| `apps/api`           | Rust       | The backend HTTP API (Axum + SQLx + PostgreSQL)                         |
| `apps/web`           | TypeScript | The React single-page application                                       |
| `packages/api-types` | generated  | The OpenAPI document and TypeScript types derived from the Rust backend |

Two package managers live side by side:

- **Cargo workspace** (`Cargo.toml` at the root) builds the Rust code.
- **pnpm workspace** (`pnpm-workspace.yaml`) installs and builds the JavaScript code.
- **Turborepo** (`turbo.json`) sits on top and runs tasks (`lint`, `test`, `build`, ...) for both, in the right order, with caching. It sees the Rust crate through `apps/api/package.json`, whose scripts only call `cargo`.

The API contract flows in one direction only:

```
Rust code (utoipa annotations)
   └─▶ packages/api-types/openapi.json
         └─▶ packages/api-types/src/schema.d.ts
               └─▶ apps/web (openapi-fetch client)
```

The Rust code is the single source of truth. If you change a DTO and forget to regenerate the types, `pnpm check:generated` fails.

## 2. Repository map

```
rust-turborepo/
├── apps/
│   ├── api/                      Rust backend
│   └── web/                      React frontend
├── packages/
│   └── api-types/                Generated OpenAPI document and TypeScript types
├── docs/                         Documentation (you are here)
├── scripts/                      Small helper scripts
├── .sqlx/                        Offline metadata for compile-time checked SQL
├── .github/workflows/ci.yml      Continuous integration
├── .config/nextest.toml          Test runner settings
└── (root config files)           Tooling, lint rules, workspace definitions
```

### 2.1 Root files

| File                                  | What it does                                                                                                                                                         |
| ------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Cargo.toml`                          | Declares the Rust workspace and holds `[workspace.lints]`, the single place where Rust lint rules are defined.                                                       |
| `Cargo.lock`                          | Exact Rust dependency versions. Committed so builds are reproducible.                                                                                                |
| `rust-toolchain.toml`                 | Pins the Rust version and the `rustfmt` and `clippy` components. `rustup` installs them automatically.                                                               |
| `rustfmt.toml`                        | Rust formatting rules.                                                                                                                                               |
| `clippy.toml`                         | Clippy settings. Allows `unwrap`, `expect` and indexing inside tests only.                                                                                           |
| `deny.toml`                           | `cargo-deny` policy: allowed licenses, security advisories, banned or duplicate crates.                                                                              |
| `typos.toml`                          | Spell-check configuration.                                                                                                                                           |
| `.config/nextest.toml`                | `cargo-nextest` settings (how tests are run and reported).                                                                                                           |
| `package.json`                        | Root scripts: `dev`, `check`, `format`, `db:*`, `sqlx:*`. This is the command surface you normally use.                                                              |
| `pnpm-workspace.yaml`                 | Lists the pnpm workspace members and which dependency build scripts may run.                                                                                         |
| `pnpm-lock.yaml`                      | Exact JavaScript dependency versions.                                                                                                                                |
| `turbo.json`                          | Turborepo task graph: task dependencies, cache inputs and outputs.                                                                                                   |
| `compose.yaml`                        | Starts PostgreSQL 17 in Docker for development and tests.                                                                                                            |
| `.env.example`                        | Documented template for the environment variables. Copy it to `.env`, which is git-ignored.                                                                          |
| `lefthook.yml`                        | Git hooks: fast checks on commit, the full `pnpm check` on push.                                                                                                     |
| `.prettierrc.json`, `.prettierignore` | Formatting rules for everything that is not Rust.                                                                                                                    |
| `.gitignore`                          | Keeps build output, `node_modules`, `.env` and caches out of git.                                                                                                    |
| `AGENTS.md`, `CLAUDE.md`              | Working rules for AI coding agents in this repository.                                                                                                               |
| `scripts/check-no-comments.sh`        | Fails when Rust, TypeScript or JavaScript source contains a comment (only `eslint-disable` directives are allowed). Runs in `pnpm check` and in the pre-commit hook. |
| `scripts/with-env.sh`                 | Runs any command with the variables from `.env` loaded. Variables that are already set win, so CI can inject its own.                                                |
| `.sqlx/`                              | One JSON file per SQL query, produced by `pnpm sqlx:prepare`. Lets the project compile without a live database (`SQLX_OFFLINE`).                                     |
| `.github/workflows/ci.yml`            | Starts PostgreSQL, then runs migrations, `pnpm check`, the generated-files check, the SQLx check and the Rust extras.                                                |

## 3. Backend: `apps/api`

```
apps/api/
├── Cargo.toml               Crate manifest (dependencies, lint inheritance)
├── package.json             Lets Turborepo call cargo (dev, lint, test, build, ...)
├── migrations/              Database schema, as numbered SQL files
├── src/
│   ├── main.rs              Binary entry point
│   ├── lib.rs               Library root: run(), shutdown handling, migrations
│   ├── app.rs               Router, OpenAPI document and middleware stack
│   ├── config.rs            Environment variables -> validated Config
│   ├── state.rs             AppState shared by every handler
│   ├── telemetry.rs         Logging setup
│   ├── error.rs             AppError and RFC 9457 problem responses
│   ├── extract.rs           Request extractors with uniform error handling
│   └── features/            One folder per feature
│       ├── mod.rs
│       ├── health/
│       ├── auth/
│       └── tasks/
└── tests/api/               Integration tests
```

### 3.1 Cross-cutting files in `src/`

| File           | What it does                                                                                                                                                                                                                                    |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `main.rs`      | Deliberately tiny. `api` starts the server. `api openapi` prints the OpenAPI JSON, which is how `packages/api-types` is generated. Any fatal error is printed with its cause chain and the process exits non-zero.                              |
| `lib.rs`       | `run()` wires everything: telemetry, config, database pool, migrations, TCP listener, then serves until SIGTERM or Ctrl-C and drains in-flight requests before closing the pool.                                                                |
| `app.rs`       | Builds the `Router`. Merges each feature's router, mounts `health` at the root and `auth` and `tasks` under `/api/v1`, and applies the middleware stack described in section 5.                                                                 |
| `config.rs`    | Reads environment variables once into a typed `Config`. Every failure names the variable and the reason, so a misconfigured deploy fails loudly at startup.                                                                                     |
| `state.rs`     | `AppState`: the database pool and the shared `Config`. Passed to handlers by Axum.                                                                                                                                                              |
| `telemetry.rs` | Initialises `tracing` with JSON logs and the `RUST_LOG` filter.                                                                                                                                                                                 |
| `error.rs`     | The one error type the HTTP layer understands (`AppError`) and its conversion to `application/problem+json`. Also holds the `error_context` middleware that logs server errors exactly once, and the panic handler. See [ERRORS.md](ERRORS.md). |
| `extract.rs`   | `ValidatedJson`, `ValidatedQuery` and `AppPath`. They wrap Axum's extractors so malformed JSON, failed validation or a bad path parameter produce the same problem format instead of Axum's default plain-text rejection.                       |

### 3.2 Anatomy of a feature

Each folder in `src/features/` is a vertical slice that owns everything about one part of the product. The files are the same in every feature, so once you read one you can read them all.

| File         | Layer       | Responsibility                                                                                          | May depend on    |
| ------------ | ----------- | ------------------------------------------------------------------------------------------------------- | ---------------- |
| `routes.rs`  | HTTP        | Route handlers: extract input, call the service, choose status codes, carry the OpenAPI annotations.    | `service`, `dto` |
| `service.rs` | Business    | The rules of the feature. Returns `Result<_, FeatureError>`. Knows nothing about HTTP.                  | `repo`, `model`  |
| `repo.rs`    | Data access | The SQL, written with the compile-time checked `sqlx::query!` macros.                                   | `model`          |
| `model.rs`   | Data        | Types that mirror database rows.                                                                        | nothing          |
| `dto.rs`     | Data        | Types for request and response bodies, with validation rules and OpenAPI schemas.                       | `model`          |
| `error.rs`   | Errors      | The feature's error enum (built with `thiserror`) and its conversion into `AppError`.                   | nothing          |
| `mod.rs`     | Boundary    | The only public surface of the feature. Declares the submodules and re-exports what other code may use. | -                |

The request flow inside a feature is always:

```
routes.rs  ──▶  service.rs  ──▶  repo.rs  ──▶  PostgreSQL
 (HTTP)        (rules)         (SQL)
```

A feature may only use another feature through what its `mod.rs` re-exports. Everything inside is `pub(crate)`, and the `unreachable_pub` lint enforces the boundary.

### 3.3 The features

**`health/`** has only `mod.rs` and `routes.rs`. `GET /healthz` is a liveness probe that always answers if the process is up. `GET /readyz` runs a query against the database and returns 503 when it fails, so an orchestrator stops sending traffic.

**`auth/`** handles accounts and sessions: `POST /api/v1/auth/register`, `login`, `logout` and `GET /api/v1/auth/me`. Besides the standard files it has three more:

| File           | What it does                                                                                                                                 |
| -------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `password.rs`  | Argon2id hashing and verification. Runs on a blocking thread so it never stalls the async runtime.                                           |
| `token.rs`     | Generates the random 256-bit session token and its SHA-256 hash. Only the hash is stored in the database.                                    |
| `extractor.rs` | `AuthUser`: an extractor that reads the session cookie and resolves the signed-in user. Any handler that takes an `AuthUser` requires login. |

`tasks/` uses `AuthUser` from `auth` through its public API, which is the model for how features collaborate.

**`tasks/`** is the CRUD feature: `GET` and `POST /api/v1/tasks`, and `GET`, `PATCH`, `DELETE /api/v1/tasks/{id}`. It demonstrates:

- ownership checks, where a missing task and another user's task are indistinguishable (404);
- optimistic concurrency, where `PATCH` must send the `version` it read and a stale one gets 409;
- keyset pagination ordered by UUIDv7 `id`, which stays fast on large tables;
- a `TaskStatus` enum shared between PostgreSQL and Rust.

### 3.4 Migrations

`migrations/` holds numbered, forward-only SQL files applied by `pnpm db:migrate` and again at server start.

| File                          | Creates                                                                |
| ----------------------------- | ---------------------------------------------------------------------- |
| `0001_users_and_sessions.sql` | `users` and `sessions` tables, with `CHECK` constraints on invariants  |
| `0002_tasks.sql`              | the `task_status` enum and the `tasks` table with its pagination index |

Constraints live in the database as well as in the Rust code, so a bug in the application becomes a loud error instead of corrupt data. The reasoning is in [ADR 0002](adr/0002-sqlx-and-forward-only-migrations.md).

### 3.5 Tests: `tests/api/`

These are integration tests compiled as one binary (`main.rs`). Each test gets its own fresh database through `#[sqlx::test]` and calls the real router in memory, with no network.

| File        | Covers                                                                                |
| ----------- | ------------------------------------------------------------------------------------- |
| `main.rs`   | Declares the test modules                                                             |
| `common.rs` | Shared helpers: build the app, send requests, register a user                         |
| `errors.rs` | The error contract: bad JSON, validation, 404/405 fallbacks, payload size, 5xx hiding |
| `auth.rs`   | Register, login, logout, session expiry, no account enumeration                       |
| `tasks.rs`  | CRUD, ownership, pagination, version conflicts                                        |

Pure unit tests live next to the code in `#[cfg(test)]` modules, for example the table in `error.rs` that maps every error variant to its status and code.

## 4. Frontend: `apps/web`

```
apps/web/
├── index.html               Vite entry document
├── package.json             Scripts and dependencies
├── vite.config.ts           Dev server (proxies /api to the backend) and Vitest config
├── tsconfig.json            Strict TypeScript settings
├── eslint.config.js         Lint rules, including feature-boundary rules
├── knip.json                Dead-code detector configuration
└── src/
    ├── main.tsx             Mounts React
    ├── index.css            Global styles
    ├── app/                 Application shell
    ├── shared/              Code used by more than one feature
    ├── features/            One folder per feature
    └── test/                Test infrastructure
```

### 4.1 Layers and the dependency rule

Dependencies point one way only, and ESLint (`no-restricted-imports`) fails the build when someone breaks it:

```
app  ──▶  features  ──▶  shared
```

- `shared/` must not import from `features/` or `app/`.
- `features/` must not import from `app/`.
- A feature must not reach into another feature's internals. It imports only from that feature's `index.ts`.

### 4.2 `src/app/`

| File         | What it does                                                                                                                 |
| ------------ | ---------------------------------------------------------------------------------------------------------------------------- |
| `App.tsx`    | Creates the `QueryClient` and the router. Every failed query is reported once, centrally, and 4xx answers are never retried. |
| `router.tsx` | The route table (`/`, `/login`, `/register`, `/tasks`). `beforeLoad` hooks redirect visitors based on the session.           |

### 4.3 `src/shared/`

| File                     | What it does                                                                                                                                                    |
| ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `env.ts`                 | Validates `import.meta.env` with zod at startup. A missing or invalid value fails immediately.                                                                  |
| `report.ts`              | The only place allowed to use `console`. Everything unexpected is reported through it.                                                                          |
| `api/client.ts`          | The typed `openapi-fetch` client built on `@app/api-types`, plus `request` and `requestEmpty` helpers that turn non-2xx responses into errors.                  |
| `api/problem.ts`         | `parseProblem()` reads a problem response, `ApiError` and `NetworkError` carry it, and `describeError()` produces the text for the UI including the request id. |
| `ui/ErrorAlert.tsx`      | The standard error display. It always shows the `request_id` so a user can quote it to support.                                                                 |
| `ui/applyFieldErrors.ts` | Maps the `errors[]` array of a 422 response onto react-hook-form fields.                                                                                        |

### 4.4 `src/features/<name>/`

The same shape in every feature:

| File or folder | What it does                                                                                  |
| -------------- | --------------------------------------------------------------------------------------------- |
| `api.ts`       | Functions that call the backend through the shared client. The only place that knows URLs.    |
| `schemas.ts`   | zod schemas for the forms and their inferred types.                                           |
| `hooks.ts`     | TanStack Query hooks (queries and mutations) built on `api.ts`, including cache invalidation. |
| `components/`  | React components for the feature, with their `*.test.tsx` files next to them.                 |
| `index.ts`     | The feature's public surface. Other code imports only from here.                              |

`features/auth/` provides the login and register pages, the shared `CredentialsForm`, and `meQuery`, which the router uses to decide redirects.

`features/tasks/` provides `TasksPage`, `TaskList`, `TaskItem` and `CreateTaskForm`.

### 4.5 `src/test/`

| File         | What it does                                                                                               |
| ------------ | ---------------------------------------------------------------------------------------------------------- |
| `setup.ts`   | Vitest setup. Starts MSW and makes any unhandled network request fail the test instead of passing quietly. |
| `server.ts`  | The MSW server instance.                                                                                   |
| `render.tsx` | A `render` helper that wraps components in the providers they need.                                        |

## 5. How one request travels

Layers are listed from the outside in:

```
SetRequestId ▶ PropagateRequestId ▶ CORS ▶ BodyLimit (64 KiB) ▶ Timeout (15 s)
   ▶ Trace ▶ error_context ▶ CatchPanic ▶ router ▶ extractor ▶ handler
```

1. A unique request id is assigned (or accepted from the caller) and echoed back in `x-request-id`.
2. Oversized bodies and slow requests are cut off before they reach any code.
3. The extractor parses and validates input. Failures become `AppError`.
4. The handler calls the service, which calls the repository.
5. Any error flows back as `AppError`. `error_context` logs server errors once with the full cause chain, and the client receives a problem body with only the code and `request_id`.

## 6. Quality gates

| Gate                  | Tool                                          | Runs in                      |
| --------------------- | --------------------------------------------- | ---------------------------- |
| Rust formatting       | `rustfmt`                                     | `pnpm check`, pre-commit     |
| Rust lint             | `clippy -D warnings` with `[workspace.lints]` | `pnpm check`, pre-commit     |
| Rust tests            | `cargo-nextest` against real PostgreSQL       | `pnpm check`                 |
| Dependencies          | `cargo-deny`, `cargo-machete`                 | `pnpm check:rust-extras`, CI |
| SQL freshness         | `cargo sqlx prepare --check`                  | `pnpm sqlx:check`, CI        |
| Web lint and types    | ESLint `strictTypeChecked`, `tsc`, `knip`     | `pnpm check`, pre-commit     |
| Web tests             | Vitest, Testing Library, MSW                  | `pnpm check`                 |
| No comments in source | `scripts/check-no-comments.sh`                | `pnpm check`, pre-commit     |
| Formatting, spelling  | Prettier, `typos`                             | pre-commit, CI               |
| Generated files       | `pnpm check:generated`                        | CI                           |

Hooks run the fast subset on every commit and the whole `pnpm check` before a push.

## 7. Key decisions

- [ADR 0001](adr/0001-session-cookies-instead-of-jwt.md): session cookies instead of JWT.
- [ADR 0002](adr/0002-sqlx-and-forward-only-migrations.md): SQLx and forward-only migrations.
- [ADR 0003](adr/0003-typescript-5-9.md): pinning TypeScript 5.9.
- [ERRORS.md](ERRORS.md): the error policy and every error code.

## 8. Not implemented on purpose

These are the usual next steps for a real product and are intentionally left out of the example:

- **Login rate limiting.** Today the login only resists account enumeration through uniform errors and equal timing. Production needs per-IP and per-account limits, for example `tower_governor` behind a reverse proxy, or at the gateway.
- **Browser end-to-end tests** (Playwright) and a **coverage threshold** (`cargo llvm-cov`).
- **Email verification, password reset** and role-based permissions.
- **Metrics and distributed tracing** (OpenTelemetry). Today there are JSON logs and a `request_id`.
