#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C.UTF-8

file="${1:?usage: check-commit-msg.sh <commit-message-file>}"
subject="$(grep -vE '^[[:space:]]*#' "$file" | sed -n '1p')"

case "$subject" in
  "Merge "* | "Revert "* | "fixup!"* | "squash!"*) exit 0 ;;
esac

strip_variation_selector() { sed 's/\xef\xb8\x8f//g' <<<"$1"; }

gitmojis=(
  ✨ 🐛 🩹 📝 🔧 👷 ♻️ ✅ ⬆️ ⬇️ 🔒️ 🔥 🎨 ⚡️ 🚀 🏗️ 🚚 ➕ ➖ 🙈 🚨 🏷️ 🔖 💄 🌐 🗃️ 🧪 ⏪️ 🎉
)

normalized="$(strip_variation_selector "$subject")"
rest=""
for emoji in "${gitmojis[@]}"; do
  bare="$(strip_variation_selector "$emoji")"
  if [[ "$normalized" == "$bare "* ]]; then
    rest="${normalized#"$bare "}"
    break
  fi
done

fail() {
  {
    echo "Invalid commit message: $1"
    echo "  subject: $subject"
    echo "Format: <gitmoji> <Imperative sentence starting with a capital, max 72 chars, no trailing period>"
    echo "Examples: ✨ Add task search | 🐛 Fix session expiry check | 📝 Update architecture guide"
    echo "Allowed gitmoji: ${gitmojis[*]}"
  } >&2
  exit 1
}

[[ -n "$rest" ]] || fail "the subject must start with a gitmoji followed by a space"
[[ "${#subject}" -le 72 ]] || fail "the subject is longer than 72 characters"
[[ "$rest" =~ ^[A-Z] ]] || fail "the text after the gitmoji must start with a capital letter"
[[ "$rest" != *. ]] || fail "the subject must not end with a period"
