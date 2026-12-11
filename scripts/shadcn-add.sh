#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../frontend"

if [[ $# -eq 0 ]]; then
  echo "Usage: just shadcn-add <component-or-block>..." >&2
  exit 2
fi

CI=1 pnpm dlx shadcn@latest add "$@" --yes </dev/null

vendor_files=$(grep -rl --include='*.ts' --include='*.tsx' 'from "cn"' src/shared/vendor || true)
if [[ -n "$vendor_files" ]]; then
  # shellcheck disable=SC2086
  sed -i 's#from "cn"#from "@/shared/vendor/shadcn/lib/utils"#' $vendor_files
fi

if grep -q '"cn":' package.json; then
  pnpm remove cn
fi
