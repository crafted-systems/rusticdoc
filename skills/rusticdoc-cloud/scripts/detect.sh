#!/usr/bin/env bash
# Reports which ways into rusticdoc Cloud this machine has. It only looks and
# changes nothing, and it never prints a key: only the part that says the
# environment and region (rd_test_eu, rd_live_us).
#
#   bash detect.sh
set -u

prefix() {
  case "$1" in
    rd_test_eu_* | rd_test_us_* | rd_live_eu_* | rd_live_us_*) printf '%s' "${1:0:10}" ;;
    *) printf 'not a rusticdoc Cloud key' ;;
  esac
}

echo "== rusticdoc Cloud =="

if [ -n "${RUSTICDOC_API_KEY:-}" ]; then
  echo "RUSTICDOC_API_KEY: set, $(prefix "$RUSTICDOC_API_KEY") (it overrides any stored key)"
else
  echo "RUSTICDOC_API_KEY: not set"
fi
[ -n "${RUSTICDOC_CLOUD_URL:-}" ] && echo "RUSTICDOC_CLOUD_URL: $RUSTICDOC_CLOUD_URL"
[ -n "${RUSTICDOC_CLOUD_PROFILE:-}" ] && echo "RUSTICDOC_CLOUD_PROFILE: $RUSTICDOC_CLOUD_PROFILE"

if ! command -v rusticdoc >/dev/null 2>&1; then
  echo "CLI: not installed. https://rusticdoc.com/docs/start/install/"
elif ! rusticdoc cloud --help >/dev/null 2>&1; then
  echo "CLI: $(rusticdoc --version 2>/dev/null), which has no 'cloud' command. Update it."
else
  echo "CLI: $(rusticdoc --version 2>/dev/null)"
  # status prints the key's prefix only, and exits 1 when not signed in.
  if out=$(rusticdoc cloud status 2>&1); then
    printf '%s\n' "$out" | sed 's/^/  /'
  else
    echo "  rusticdoc cloud status failed. If it is not signed in, the person runs: rusticdoc cloud login"
    printf '%s\n' "$out" | sed -n '/^error:/s/^/  /p'
  fi
fi

echo "MCP: if this assistant has the rusticdoc connector, its whoami tool says who it acts for."
