## Global Rules

- English is the primary language (code, commits, docs, etc.). Vietnamese is used only when talking to the user.
- No comments in code; let the code explain itself. Enforced by `scripts/check-no-comments.sh` (`pnpm check:comments`).
- Always read the existing patterns before writing code so the codebase stays consistent and clean.
- Rules that are plain text in AGENTS.md should, where possible, be turned into tools, lints, hooks or scripts that check them automatically.
- Before committing, remove files that dirty the repo and any sensitive files. At the end of a session, verify and commit; never leave overlapping diffs.
