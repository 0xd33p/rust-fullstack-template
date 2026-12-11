# ADR 0003: Pin TypeScript 5.9

The frontend pins `typescript@~5.9`, although TypeScript 7.0 (the native compiler) and 6.0 exist.

Two build tools cannot run on anything newer, checked against the npm registry and the upstream issue trackers on 2026-12-11:

- `typescript-eslint` 8.75.0 declares the peer range `typescript >=4.8.4 <6.1.0`. TypeScript 7 no longer ships the JavaScript compiler API it is built on. Requests to support TypeScript 7.0.2 were closed as not planned, and the tracking issue (#10940, use tsgo for type information) is still open.
- `openapi-typescript` 7.13.0 declares the peer range `typescript ^5.x`. It generates `src/shared/api/schema.d.ts`.

Dependabot is told to skip major `typescript` updates (`.github/dependabot.yml`). Remove the pin and that ignore rule once both tools support the newer compiler, then adopt it in one change.

Type checking is the only part that would gain from TypeScript 7 today, and `tsc` already takes a few seconds on this codebase.
