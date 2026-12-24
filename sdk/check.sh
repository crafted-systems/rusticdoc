#!/usr/bin/env bash
# Builds each generated client and runs it against a service started from an
# image: sdk/check.sh ghcr.io/crafted-systems/rusticdoc:0.10.2
#
# Each client makes five calls with the sample invoice: version, template
# upload, render to PDF, metadata write and metadata read. Run sdk/generate.sh
# first. Needs Docker, Node.js 20+, Python 3.9+, Go and Rust.
set -euo pipefail
cd "$(dirname "$0")/.."

image="${1:?usage: sdk/check.sh <image> [typescript|python|go|rust]...}"; shift
languages=("$@"); [ ${#languages[@]} -gt 0 ] || languages=(typescript python go rust)
port="${RUSTICDOC_CHECK_PORT:-9037}"
base="http://127.0.0.1:$port"
template="$PWD/site/public/samples/invoice-template.docx"
data="$PWD/site/public/samples/invoice.json"
work="$(mktemp -d)"

name="rusticdoc-sdk-check-$$"
cleanup() { docker rm -f "$name" > /dev/null 2>&1 || true; rm -rf "$work"; }
trap cleanup EXIT
docker run -d --name "$name" -p "127.0.0.1:$port:9027" \
  -e RUSTICDOC_STORE=file:///data --tmpfs /data:uid=1001,gid=1001 "$image" > /dev/null
for _ in $(seq 1 60); do curl -sf "$base/health" > /dev/null && break; sleep 1; done
curl -sf "$base/health" > /dev/null || { docker logs "$name" | tail -20; echo "the service did not start"; exit 1; }

for language in "${languages[@]}"; do
  case "$language" in
    typescript)
      # From the lock, and without running any package's install script.
      (cd sdk/typescript && npm ci --ignore-scripts --no-audit --no-fund --silent && npm run --silent build)
      node sdk/smoke/smoke.mjs "$base" "$template" "$data"
      ;;
    python)
      python3 -m venv "$work/venv"
      "$work/venv/bin/pip" install --quiet ./sdk/python
      "$work/venv/bin/python" sdk/smoke/smoke.py "$base" "$template" "$data"
      ;;
    go)
      (cd sdk/go && go mod tidy > /dev/null 2>&1 && go build ./... && go vet .)
      (cd sdk/smoke/go && go mod tidy > /dev/null 2>&1 && go run . "$base" "$template" "$data")
      ;;
    rust)
      cargo run --quiet --manifest-path sdk/smoke/rust/Cargo.toml -- "$base" "$template" "$data"
      ;;
    *) echo "no such client: $language" >&2; exit 2 ;;
  esac
done
