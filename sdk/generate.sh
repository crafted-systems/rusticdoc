#!/usr/bin/env bash
# Generates the client libraries from openapi.json and makes each a package
# that can be published: its name, version, licence and README.
#
#   sdk/generate.sh                 all three
#   sdk/generate.sh typescript      one of typescript, python, go
#
# The generator runs from its Docker image, so nothing else needs installing
# but python3. After a change to what the TypeScript package depends on, make
# its lock again: (cd sdk/typescript && npm install --package-lock-only
# --ignore-scripts && cp package-lock.json ../typescript.lock.json) The version is the one openapi.json carries.
set -euo pipefail
cd "$(dirname "$0")/.."

# By digest, so the code that writes the clients cannot change under a tag.
GENERATOR="${GENERATOR:-openapitools/openapi-generator-cli:v7.12.0@sha256:338dc617d26fb4a515891dee8a5c345ad302e191c6010c6a1f77ed6f6ff7476a}"
version="$(python3 -c 'import json; print(json.load(open("openapi.json"))["info"]["version"])')"

generate() {
  local out="$1"; shift
  rm -rf "sdk/$out" && mkdir -p "sdk/$out"
  # As the caller, so the files are not root's on Linux. The generator sees
  # the description, read-only, and its own output folder, and has no network.
  docker run --rm --network none -u "$(id -u):$(id -g)" \
    -v "$PWD/openapi.json:/in/openapi.json:ro" -v "$PWD/sdk/$out:/out" "$GENERATOR" generate \
    -i /in/openapi.json -o /out "$@" > /dev/null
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
