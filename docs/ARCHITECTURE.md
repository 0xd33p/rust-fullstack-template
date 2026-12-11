# Architecture

This guide is a tour of the repository for someone who has never seen it. Read it top to bottom once, then use it as a map: every folder and every important file is listed with the job it does.

## 1. The big picture

The repository has two independent projects that talk over HTTP, plus a few files shared at the top:

| Folder      | Language   | Role                                     | Tool that builds it |
| ----------- | ---------- | ---------------------------------------- | ------------------- |
| `backend/`  | Rust       | The HTTP API (Axum + SQLx + PostgreSQL)  | Cargo               |
| `frontend/` | TypeScript | The React single-page application (Vite) | pnpm                |

Each folder is self-contained. You can `cd backend && cargo test` or `cd frontend && pnpm test` without anything else. There is no monorepo tool: the root `justfile` is a list of named shortcuts that run the right commands in the right folder (`just check` runs everything CI runs).

**What is Cargo?** Cargo is Rust's build tool and package manager, the equivalent of `npm` + `tsc` + `vitest` in one. `backend/Cargo.toml` is its `package.json` and `backend/Cargo.lock` is its lockfile. A "crate" is a Rust package. `backend/target/` is where it puts build output (like `dist/`) and is never committed.

The API contract flows in one direction only:

```
Rust code (utoipa annotations)
   └─▶ frontend/openapi.json                    (just gen-api)
         └─▶ frontend/src/shared/api/schema.d.ts
               └─▶ the typed openapi-fetch client
```

The Rust code is the single source of truth. If you change a DTO and forget to regenerate the types, `just gen-api-check` fails.

## 2. Repository map

```
rust-fullstack-template/
├── backend/                      Rust API (its own Cargo project)
├── frontend/                     React app (its own pnpm project)
├── docs/                         Documentation (you are here)
├── scripts/                      Small helper scripts used by just and the git hooks
├── .githooks/                    Git hooks (commit message, format, lint, full check)
├── .github/workflows/ci.yml      Continuous integration
└── (root files)                  Task runner, formatting, Docker, agent rules
```

### 2.1 Root files

| File                                                        | What it does                                                                                                                                                                                                              |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `justfile`                                                  | The command surface. `just` lists every recipe: `setup`, `dev`, `check`, `format`, `db-up`, `db-migrate`, `gen-api`, ... It loads `.env` automatically and never overrides variables that are already set.                |
| `compose.yaml`                                              | Starts PostgreSQL 17 in Docker for development and tests.                                                                                                                                                                 |
| `.env.example`                                              | Documented template for the environment variables. Copy it to `.env`, which is git-ignored.                                                                                                                               |
| `.prettierrc.json`, `.prettierignore`                       | Formatting rules for everything that is not Rust (Markdown, YAML, JSON, TypeScript).                                                                                                                                      |
| `.editorconfig`                                             | Editor settings (UTF-8, LF, final newline, indentation) so every editor produces the same bytes.                                                                                                                          |
| `.gitattributes`                                            | Forces LF line endings so formatting never differs between operating systems.                                                                                                                                             |
| `typos.toml`                                                | Spell-check configuration.                                                                                                                                                                                                |
| `.gitignore`                                                | Keeps build output, `node_modules` and `.env` out of git.                                                                                                                                                                 |
| `AGENTS.md`, `CLAUDE.md`                                    | Working rules for AI coding agents in this repository.                                                                                                                                                                    |
| `scripts/check-no-comments.sh`                              | Fails when Rust, TypeScript or JavaScript source contains a comment (only `eslint-disable` directives are allowed).                                                                                                       |
| `scripts/check-file-size.sh`, `scripts/file-size-allow.txt` | Fails when a Rust file has more than 300 code lines, unless the file is listed in the allowlist with a reason. Stale allowlist entries fail too.                                                                          |
| `scripts/check-commit-msg.sh`                               | Validates a commit message: a gitmoji, a space, then a capitalised imperative sentence of at most 72 characters without a trailing period.                                                                                |
| `.githooks/pre-commit`                                      | Runs the formatting check (Rust and everything else), the no-comments check, the spell-check and the lints for the side you touched.                                                                                      |
| `.githooks/commit-msg`                                      | Rejects commit messages that break the gitmoji rule.                                                                                                                                                                      |
| `.githooks/pre-push`                                        | Runs the whole `just check` before anything leaves your machine.                                                                                                                                                          |
| `.github/dependabot.yml`                                    | Weekly dependency update pull requests for Cargo, npm (pnpm), GitHub Actions and Docker Compose, with minor and patch updates grouped, a cooldown for new releases and major `typescript` updates skipped (see ADR 0003). |
| `.github/workflows/ci.yml`                                  | Starts PostgreSQL, applies migrations and runs `just check`, the same gate as the pre-push hook.                                                                                                                          |

Hooks are enabled by `just setup` (it sets `core.hooksPath` to `.githooks`). They fail loudly when a required tool is missing instead of skipping the check.

## 3. Backend: `backend/`

```
backend/
├── Cargo.toml               Crate manifest: dependencies and the single place where Rust lint rules live
├── Cargo.lock               Exact dependency versions
├── rust-toolchain.toml      Pins the Rust version, rustfmt and clippy
├── rustfmt.toml             Rust formatting rules
├── clippy.toml              Clippy settings (unwrap, expect and indexing allowed in tests only)
├── deny.toml                cargo-deny policy: licenses, security advisories, banned crates
├── .config/nextest.toml     Test runner settings
├── .sqlx/                   One JSON file per SQL query, from `just sqlx-prepare`; lets the project compile without a database
├── migrations/              Database schema, as numbered SQL files
├── src/
│   ├── main.rs              Binary entry point
│   ├── lib.rs               Library root: run(), shutdown handling, migrations
│   ├── app.rs               Router, OpenAPI document and middleware stack
│   ├── config.rs            Environment variables -> validated Config
│   ├── state.rs             AppState shared by every handler
│   ├── telemetry.rs         Logging setup
│   ├── error/               AppError and RFC 9457 problem responses (one folder, one file per responsibility)
│   ├── extract.rs           Request extractors with uniform error handling
│   └── features/            One folder per feature
│       ├── mod.rs
│       ├── health/
│       ├── auth/
│       └── tasks/
└── tests/api/               Integration tests
```

### 3.1 Cross-cutting files in `src/`

| File           | What it does                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| -------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `main.rs`      | Deliberately tiny. `api` starts the server. `api openapi` prints the OpenAPI JSON, which is how `frontend/openapi.json` is generated. Any fatal error is printed with its cause chain and the process exits non-zero.                                                                                                                                                                                                                                                                                                            |
| `lib.rs`       | `run()` wires everything: telemetry, config, database pool, migrations, TCP listener, then serves until SIGTERM or Ctrl-C and drains in-flight requests before closing the pool.                                                                                                                                                                                                                                                                                                                                                 |
| `app.rs`       | Builds the `Router`. Merges each feature's router, mounts `health` at the root and `auth` and `tasks` under `/api/v1`, and applies the middleware stack described in section 5.                                                                                                                                                                                                                                                                                                                                                  |
| `config.rs`    | Reads environment variables once into a typed `Config`. Every failure names the variable and the reason, so a misconfigured deploy fails loudly at startup.                                                                                                                                                                                                                                                                                                                                                                      |
| `state.rs`     | `AppState`: the database pool and the shared `Config`. Passed to handlers by Axum.                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `telemetry.rs` | Initialises `tracing` with JSON logs and the `RUST_LOG` filter.                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `error/`       | The one error type the HTTP layer understands (`AppError`) and its conversion to `application/problem+json`, split by responsibility: `app_error.rs` (the error enum, its mapping to a problem and the `From` conversions), `problem.rs` (the RFC 9457 body and how it is rendered), `middleware.rs` (`error_context`, which logs server errors exactly once, and the panic handler) and `tests.rs`. `mod.rs` re-exports the public names, so the rest of the code imports `crate::error::AppError`. See [ERRORS.md](ERRORS.md). |
| `extract.rs`   | `ValidatedJson`, `ValidatedQuery` and `AppPath`. They wrap Axum's extractors so malformed JSON, failed validation or a bad path parameter produce the same problem format instead of Axum's default plain-text rejection.                                                                                                                                                                                                                                                                                                        |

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

| File           | What it does                                                                                                                                                                                                  |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `bootstrap.rs` | `ensure_admin`: creates the first admin from `ADMIN_EMAIL` and `ADMIN_PASSWORD` at startup. It never overwrites an existing admin, and it stops startup if that email already belongs to a non-admin account. |
| `password.rs`  | Argon2id hashing and verification. Runs on a blocking thread so it never stalls the async runtime.                                                                                                            |
| `token.rs`     | Generates the random 256-bit session token and its SHA-256 hash. Only the hash is stored in the database.                                                                                                     |
| `extractor.rs` | `AuthUser`: an extractor that reads the session cookie and resolves the signed-in user. Any handler that takes an `AuthUser` requires login.                                                                  |

`tasks/` uses `AuthUser` from `auth` through its public API, which is the model for how features collaborate.

**`tasks/`** is the CRUD feature: `GET` and `POST /api/v1/tasks`, and `GET`, `PATCH`, `DELETE /api/v1/tasks/{id}`. It demonstrates:

- ownership checks, where a missing task and another user's task are indistinguishable (404);
- optimistic concurrency, where `PATCH` must send the `version` it read and a stale one gets 409;
- keyset pagination ordered by UUIDv7 `id`, which stays fast on large tables;
- a `TaskStatus` enum shared between PostgreSQL and Rust.

### 3.4 Migrations

`migrations/` holds numbered, forward-only SQL files applied by `just db-migrate` and again at server start.

| File                          | Creates                                                                |
| ----------------------------- | ---------------------------------------------------------------------- |
| `0001_users_and_sessions.sql` | `users` and `sessions` tables, with `CHECK` constraints on invariants  |
| `0002_tasks.sql`              | the `task_status` enum and the `tasks` table with its pagination index |
| `0003_user_role.sql`          | the `user_role` enum (`user`, `admin`) and `users.role`                |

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

Pure unit tests live next to the code in `#[cfg(test)]` modules, for example the table in `error/tests.rs` that maps every error variant to its status and code.

## 4. Frontend: `frontend/`

```
frontend/
├── index.html               Vite entry document
├── package.json             Scripts and dependencies
├── pnpm-lock.yaml           Exact dependency versions
├── openapi.json             OpenAPI document generated from the Rust code (never edit by hand)
├── vite.config.ts           Dev server (proxies /api to the backend) and Vitest config
├── tsconfig.json            Strict TypeScript settings
├── eslint.config.js         Lint rules, including feature-boundary rules
├── knip.json                Dead-code detector configuration
├── components.json          shadcn/ui CLI configuration (aliases point into src/shared)
└── src/
    ├── main.tsx             Mounts React
    ├── index.css            Tailwind import and the shadcn theme variables (light and dark)
    ├── app/                 Application shell
    ├── layouts/             Reusable page shells (auth, dashboard)
    ├── shared/              Code used by more than one feature
    ├── features/            One folder per feature
    └── test/                Test infrastructure
```

### 4.1 Layers and the dependency rule

Dependencies point one way only, and ESLint (`no-restricted-imports`) fails the build when someone breaks it:

```
app  ──▶  features  ──▶  layouts  ──▶  shared
```

- `shared/` must not import from `layouts/`, `features/` or `app/`.
- `layouts/` must not import from `features/` or `app/`.
- `features/` must not import from `app/`.
- A feature must not reach into another feature's internals. It imports only from that feature's `index.ts`.

### 4.2 `src/app/`

| File         | What it does                                                                                                                 |
| ------------ | ---------------------------------------------------------------------------------------------------------------------------- |
| `App.tsx`    | Creates the `QueryClient` and the router. Every failed query is reported once, centrally, and 4xx answers are never retried. |
| `router.tsx` | The route table (`/`, `/login`, `/register`, `/tasks`). `beforeLoad` hooks redirect visitors based on the session.           |

### 4.3 `src/shared/`

| File                                         | What it does                                                                                                                                                                    |
| -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `env.ts`                                     | Validates `import.meta.env` with zod at startup. A missing or invalid value fails immediately.                                                                                  |
| `report.ts`                                  | The only place allowed to use `console`. Everything unexpected is reported through it.                                                                                          |
| `api/client.ts`                              | The typed `openapi-fetch` client built on `api/schema.d.ts` (generated, never edit by hand), plus `request` and `requestEmpty` helpers that turn non-2xx responses into errors. |
| `api/problem.ts`                             | `parseProblem()` reads a problem response, `ApiError` and `NetworkError` carry it, and `describeError()` produces the text for the UI including the request id.                 |
| `components/ErrorAlert.tsx`                  | The standard error display. It always shows the `request_id` so a user can quote it to support.                                                                                 |
| `lib/applyFieldErrors.ts`                    | Maps the `errors[]` array of a 422 response onto react-hook-form fields.                                                                                                        |
| `ui/`, `hooks/use-mobile.ts`, `lib/utils.ts` | Generated by the shadcn CLI (all components are installed). Never edited by hand (see 4.3.1).                                                                                   |

#### 4.3.1 Where UI code lives

| Folder              | Who writes it                   | Rule                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `shared/ui`         | The shadcn CLI                  | Frozen, flat, one file per component (all installed). Add or update only with `just shadcn-add <name>`. Excluded from ESLint, Prettier, the comment check, `jscpd` and `tsc`.                                                             |
| `layouts/`          | shadcn blocks, wired to props   | The page shells: `auth/AuthLayout` (from `login-01`/`signup-01`) and `dashboard/` (from `dashboard-01`: `DashboardLayout`, `app-sidebar`, `nav-main`, `nav-user`, `site-header`). The shell is fixed; the page content is the `children`. |
| `features/auth`     | shadcn blocks, wired to the API | `login-form.tsx` and `signup-form.tsx` come from `login-01` and `signup-01`; the markup is the template's, with react-hook-form, zod and the auth mutations added.                                                                        |
| `shared/components` | Us                              | App-specific glue over shadcn parts (`ErrorAlert`). Build from shadcn components first; write a new one only when none fits.                                                                                                              |

How a block is adopted: run `just shadcn-add <block>` (the CLI drops the files flat into `shared/components`), move them to where they belong, then replace only the hard-coded demo data and dead links with real calls. The CLI skips each block's `page.tsx` (it targets Next.js `app/`), so the page shell is rebuilt from the registry's `page.tsx`, with the content area turned into `children`.

Demo-only parts of `dashboard-01` (revenue cards, chart, data table, document and help menus) were removed because no API backs them.

Other generated files (`shared/hooks/use-mobile.ts`, `shared/hooks/use-highlighted-code.ts`, `shared/lib/utils.ts`, `shared/lib/highlighter.tsx`) are listed explicitly in the tool exclusions, so hooks and helpers we write ourselves are still linted.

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

| Gate                  | Tool                                               | Runs in                                   |
| --------------------- | -------------------------------------------------- | ----------------------------------------- |
| Formatting            | `rustfmt`, Prettier                                | `just format-check`, pre-commit, CI       |
| Spelling              | `typos`                                            | `just lint-typos`, pre-commit, CI         |
| No comments in source | `scripts/check-no-comments.sh`                     | `just lint-comments`, pre-commit, CI      |
| File size             | `scripts/check-file-size.sh`, ESLint `max-lines`   | `just lint-size`, pre-commit, CI          |
| Duplication           | `jscpd` (exact, renamed and near-identical)        | `just lint-duplication`, CI               |
| Complexity            | clippy `cognitive_complexity`, ESLint `complexity` | `just backend-lint`, `just frontend-lint` |
| Commit message        | `scripts/check-commit-msg.sh`                      | `commit-msg` hook                         |
| Rust lint             | `clippy -D warnings` with `[lints]`                | `just backend-lint`, pre-commit, CI       |
| Rust tests            | `cargo-nextest` against real PostgreSQL            | `just backend-test`, CI                   |
| Dependencies          | `cargo-deny`, `cargo-machete`                      | `just backend-extras`, CI                 |
| SQL freshness         | `cargo sqlx prepare --check`                       | `just sqlx-check`, CI                     |
| Web lint and types    | ESLint `strictTypeChecked`, `tsc`, `knip`          | `just frontend-lint`, pre-commit, CI      |
| Web tests             | Vitest, Testing Library, MSW                       | `just frontend-test`, CI                  |
| Generated files       | regenerate, then `git diff --exit-code`            | `just gen-api-check`, CI                  |

The pre-commit hook checks formatting on every commit (so unformatted code can never be committed and a later `just format` never produces a surprise diff), and the pre-push hook runs the whole `just check`. Formatting is never applied silently by a hook: it fails and tells you to run `just format`.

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
