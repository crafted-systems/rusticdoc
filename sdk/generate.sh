#!/usr/bin/env bash
# Generates the client libraries from openapi.json and makes each a package
# that can be published: its name, version, licence and README.
#
#   sdk/generate.sh                 all three
#   sdk/generate.sh typescript      one of typescript, python, go
#
# The generator runs from its Docker image, so nothing else needs installing
# but python3. The version is the one openapi.json carries.
set -euo pipefail
cd "$(dirname "$0")/.."

GENERATOR="${GENERATOR:-openapitools/openapi-generator-cli:v7.12.0}"
version="$(python3 -c 'import json; print(json.load(open("openapi.json"))["info"]["version"])')"

generate() {
  local out="$1"; shift
  rm -rf "sdk/$out"
  # As the caller, so the files are not root's on Linux.
  docker run --rm -u "$(id -u):$(id -g)" -v "$PWD:/local" "$GENERATOR" generate \
    -i /local/openapi.json -o "/local/sdk/$out" "$@" > /dev/null
  python3 sdk/finish.py "$out" "$version"
  echo "sdk/$out $version"
}

typescript() {
  generate typescript -g typescript-fetch \
    --additional-properties=npmName=@rusticdoc/client,supportsES6=true,typescriptThreePlus=true \
    --global-property skipFormModel=false
}

python() {
  generate python -g python \
    --additional-properties=packageName=rusticdoc,projectName=rusticdoc,packageVersion="$version"
}

go() {
  generate go -g go \
    --additional-properties=packageName=rusticdoc,packageVersion="$version" \
    --git-user-id crafted-systems --git-repo-id rusticdoc/sdk/go \
    --parameter-name-mappings ctx=templateCtx
}

case "${1:-all}" in
  typescript) typescript ;;
  python) python ;;
  go) go ;;
  all) typescript; python; go ;;
  *) echo "usage: sdk/generate.sh [typescript|python|go]" >&2; exit 2 ;;
esac
