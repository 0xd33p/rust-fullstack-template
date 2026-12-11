# ADR 0002: SQLx with compile-time checked queries, forward-only migrations

**Decision.** Use `sqlx::query!` and `query_as!`: wrong SQL, wrongly typed columns and missing columns are **compile errors**.
The query metadata is committed in `backend/.sqlx/` (`just sqlx-prepare`). CI and the release build use `SQLX_OFFLINE=true`, so no database is needed to compile,
and `just sqlx-check` fails when the metadata is stale.

**Migrations.** Plain, numbered, forward-only SQL (no `down`). Mistakes are fixed with a new migration, and an applied migration file is never edited,
because SQLx verifies its checksum. Important constraints (normalised email, lengths, the status enum) live as **CHECK constraints and enums in the database**,
so a bug in the application becomes a loud error instead of silently dirty data. Migrations run at server start; larger systems should move them into a separate deploy step.

**Why not an ORM.** The SQL stays visible, there is no magic, and compile-time checking is still available.
