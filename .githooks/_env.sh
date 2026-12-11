cd "$(git rev-parse --show-toplevel)"
if [[ -f "$HOME/.cargo/env" ]]; then
  . "$HOME/.cargo/env"
fi
for tool in just cargo; do
  command -v "$tool" >/dev/null || {
    echo "Git hook cannot find '$tool' on PATH. Install it (see README) and retry." >&2
    exit 1
  }
done
