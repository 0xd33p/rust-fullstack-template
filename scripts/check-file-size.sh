#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

limit="${FILE_SIZE_LIMIT:-300}"
allowlist=scripts/file-size-allow.txt

declare -A allowed=()
if [[ -f "$allowlist" ]]; then
  while IFS= read -r line; do
    [[ -z "$line" ]] && continue
    path="${line%%:*}"
    reason="${line#*:}"
    if [[ "$path" == "$line" || -z "${reason// /}" ]]; then
      echo "$allowlist: '$line' must look like 'path: reason' with a non-empty reason." >&2
      exit 1
    fi
    allowed["$path"]=1
  done <"$allowlist"
fi

errors=()
declare -A seen=()
while IFS= read -r file; do
  [[ -f "$file" ]] || continue
  lines=$(grep -cv '^[[:space:]]*$' "$file" || true)
  if ((lines <= limit)); then
    continue
  fi
  seen["$file"]=1
  if [[ -z "${allowed[$file]:-}" ]]; then
    errors+=("$file has $lines code lines (limit $limit). Split it by responsibility and move code, do not copy it, or justify it in $allowlist.")
  fi
done < <(
  git ls-files --cached --others --exclude-standard -- 'backend/**/*.rs' \
    ':!:backend/tests/**' ':!:**/tests.rs'
)

for path in "${!allowed[@]}"; do
  if [[ -z "${seen[$path]:-}" ]]; then
    errors+=("$allowlist lists $path, but it is missing or within the limit. Remove the entry.")
  fi
done

if ((${#errors[@]} > 0)); then
  printf '%s\n' "${errors[@]}" >&2
  exit 1
fi
