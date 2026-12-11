#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

full_line='^[[:space:]]*(//|/\*|\*[[:space:]/]|\*$)'
trailing='[;{},)][[:space:]]+//[[:space:]]'

violations=$(
  git ls-files --cached --others --exclude-standard -- \
    'backend/**/*.rs' 'frontend/**/*.ts' 'frontend/**/*.tsx' 'frontend/**/*.js' \
    ':!:frontend/src/shared/api/schema.d.ts' ':!:frontend/src/shared/ui/**' ':!:frontend/src/shared/hooks/use-mobile.ts' ':!:frontend/src/shared/hooks/use-highlighted-code.ts' ':!:frontend/src/shared/lib/highlighter.tsx' ':!:frontend/src/shared/lib/utils.ts' |
    while IFS= read -r file; do [[ -f "$file" ]] && printf '%s\n' "$file"; done |
    xargs -r grep -nE -e "$full_line" -e "$trailing" /dev/null |
    grep -vE 'eslint-(disable|enable)' || true
)

if [[ -n "$violations" ]]; then
  echo "Comments are not allowed in source files (see AGENTS.md). Make the code self-explanatory instead:" >&2
  echo "$violations" >&2
  exit 1
fi
