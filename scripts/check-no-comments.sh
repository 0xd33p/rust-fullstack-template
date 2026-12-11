#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

full_line='^[[:space:]]*(//|/\*|\*[[:space:]/]|\*$)'
trailing='[;{},)][[:space:]]+//[[:space:]]'

violations=$(
  git ls-files --cached --others --exclude-standard -- \
    'apps/**/*.rs' 'apps/**/*.ts' 'apps/**/*.tsx' 'apps/**/*.js' \
    'packages/**/*.ts' 'packages/**/*.js' ':!:packages/api-types/src/schema.d.ts' |
    xargs -r grep -nE -e "$full_line" -e "$trailing" /dev/null |
    grep -vE 'eslint-(disable|enable)' || true
)

if [[ -n "$violations" ]]; then
  echo "Comments are not allowed in source files (see AGENTS.md). Make the code self-explanatory instead:" >&2
  echo "$violations" >&2
  exit 1
fi
