# Error policy

Principle: **every error is visible, exactly once, in the right place.** No error is swallowed.

## Contract with the client (RFC 9457)

Every 4xx/5xx response, including the 404, 405, timeout and oversized-body responses produced by middleware, has
`Content-Type: application/problem+json`:

```json
{
  "type": "urn:problem:task.version_conflict",
  "title": "Conflict",
  "status": 409,
  "detail": "The task changed since you loaded it (current version is 2). Reload it and apply your change again.",
  "code": "task.version_conflict",
  "request_id": "689fbb1d-2e80-4db5-81fe-d70344270e3a",
  "errors": []
}
```

- `code` is stable and meant for machines (the frontend branches on it). `title` and `detail` are meant for people.
- `request_id` matches the `x-request-id` header and the `request_id` field in the server logs.
- 5xx responses **have no `detail`**: no SQL, paths or cause chains leak. Only the `request_id`.
- 422 responses carry `errors[]` with `field`, `code` and `message` for every invalid field, in a stable order.

## Server side: who does what

| Layer                        | Responsibility                                                                                                      |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `repo`                       | Returns the raw `sqlx::Error` and does not guess its meaning.                                                       |
| `service`                    | Translates into the feature error (`TaskError`, `AuthError`) with `thiserror`. Decides NotFound vs Conflict.        |
| `routes`                     | Only `?`. `From<FeatureError> for AppError` maps to a status and a `code`.                                          |
| `error_context` (middleware) | Attaches the `request_id`, **logs each 5xx once with its full `source()` chain**, normalises non-problem responses. |
| `CatchPanicLayer`            | Turns a panic into a 500 problem that passes through the same middleware, so it is logged.                          |
| `main`                       | Startup failures (config, database, bind) print the cause chain and exit with a non-zero code.                      |

Lints protect this policy (`Cargo.toml`, `[workspace.lints]`): `unwrap`, `expect`, `panic`, `let _ = <Result>`,
`.ok()` that discards a result, `map_err(|_| ..)`, indexing that can panic and `println!` are all denied.

## Client side

`request()` and `requestEmpty()` (`apps/web/src/shared/api/client.ts`) always throw one of two errors:

- `ApiError`: the server answered with an error. A body that is not a problem document becomes
  `client.unexpected_response`, so the failure is exposed rather than hidden.
- `NetworkError`: there was no HTTP response.

`describeError()` is the single place that decides what the user sees, and `ErrorAlert` always shows `Reference: <request_id>`.
`QueryCache.onError` reports every query failure through `reportError()`. ESLint forbids empty `catch {}` blocks and unhandled promises.

## Error code catalogue

The Rust test `errors_md_documents_every_code` fails if a code is added without being listed in this table.

| `code`                           | HTTP | When                                                                                     |
| -------------------------------- | ---- | ---------------------------------------------------------------------------------------- |
| `request.invalid_json`           | 400  | The body is not valid JSON.                                                              |
| `request.invalid_body`           | 400  | Valid JSON with a missing or wrongly typed field (the detail names the path).            |
| `request.body_unreadable`        | 400  | The body could not be read.                                                              |
| `request.unsupported_media_type` | 400  | `Content-Type: application/json` is missing.                                             |
| `request.invalid_path`           | 400  | A path parameter is invalid (for example an id that is not a UUID).                      |
| `request.invalid_query`          | 400  | The query string has a wrongly typed value.                                              |
| `request.validation_failed`      | 422  | A field failed validation; see `errors[]`.                                               |
| `request.too_large`              | 413  | The body is larger than 64 KiB.                                                          |
| `request.timeout`                | 408  | Processing took longer than 15 seconds.                                                  |
| `request.rejected`               | 4xx  | Any other 4xx produced by the infrastructure layer.                                      |
| `route.not_found`                | 404  | The path does not exist.                                                                 |
| `route.method_not_allowed`       | 405  | Wrong HTTP method.                                                                       |
| `auth.email_taken`               | 409  | The email is already registered.                                                         |
| `auth.invalid_credentials`       | 401  | Wrong email **or** password (indistinguishable on purpose, to stop account enumeration). |
| `auth.unauthenticated`           | 401  | The session cookie is missing, expired or invalid.                                       |
| `task.not_found`                 | 404  | The task does not exist **or belongs to someone else** (indistinguishable on purpose).   |
| `task.version_conflict`          | 409  | The submitted `version` is stale; the detail gives the current version.                  |
| `database.unavailable`           | 503  | A database connection could not be obtained.                                             |
| `internal`                       | 500  | Unexpected failure; look it up in the logs by `request_id`.                              |

Frontend-only code: `client.unexpected_response` (the server returned an error that is not a problem document).
