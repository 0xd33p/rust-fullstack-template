#!/usr/bin/env bash
# Run a command with variables from the repo-root .env (if present). Existing env vars win,
# so CI can inject its own DATABASE_URL without a .env file.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ -f "$root/.env" ]]; then
  while IFS='=' read -r key value; do
    [[ -z "$key" || "$key" == \#* ]] && continue
    [[ -z "${!key+x}" ]] && export "$key=$value"
  done < "$root/.env"
fi
exec "$@"
