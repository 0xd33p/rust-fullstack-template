# ADR 0001: Session cookies instead of JWT

**Status:** accepted

**Context.** A React SPA and an API on the same site. We need real logout, the ability to revoke a session, and no token readable from JavaScript.

**Decision.** A random 256-bit token in a `HttpOnly; SameSite=Lax; Secure` cookie (`Secure` is enabled in production).
The server stores only the **SHA-256 of the token** (`sessions.token_hash`), so a leaked database is not enough to impersonate anyone.
Passwords are hashed with Argon2id, running inside `spawn_blocking`.

**Why not JWT.** A JWT cannot be revoked before it expires unless a deny list is added, which brings state back,
and a JWT kept in `localStorage` can be read by XSS. At this scale a Postgres-backed session is simpler and safer.

**CSRF.** `SameSite=Lax`, an API that only accepts `application/json` (which forces a CORS preflight for foreign origins),
and CORS limited to exactly one origin. If cross-site form POSTs are ever needed, add a CSRF token.

**Trade-off.** Every authenticated request costs one database query (by primary key, so it is indexed). If the system ever needs
very large horizontal scale, add a short-lived cache rather than changing the model.
