#!/usr/bin/env bash
# Rebuilds the template gallery: the Word templates, the PDF each one makes
# and the picture the site shows of it, using a running service. Every
# template has to validate with no finding and no missing font. Needs curl,
# jq, python-docx and pymupdf, and SERVICE set if the service is not on
# localhost:9027.
#
# A PDF carries the time it was made, so two runs never give the same bytes.
# A PDF and its picture are replaced only when a page looks different, which
# leaves `git status` clean when a new release draws every template as before.
set -euo pipefail
cd "$(dirname "$0")/../.."
SERVICE="${SERVICE:-http://localhost:9027}"
PY="${PYTHON:-python3}"
OUT=public/samples/gallery
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT

"$PY" samples/gallery/build.py "$OUT"

render() { # name, template, data
  local name="$1" template="$2" data="$3" partial
  # A template's partials sit beside it as <name>.<partial>.txt and go with every request.
  local with=()
  for partial in "$OUT/$name".*.txt; do
    [ -e "$partial" ] && with+=(-F "partials=@$partial")
  done
  curl -sS --fail-with-body -F template=@"$template" -F "data=<$data" ${with[@]+"${with[@]}"} \
    "$SERVICE/v1/templates/validate" -o "$TMP/$name.json"
  if ! jq -e '.ok and .diagnostics == [] and .missing_fonts == [] and .font_substitutes == []' \
      "$TMP/$name.json" > /dev/null; then
    echo "$name does not validate cleanly:" >&2
    jq '{error, diagnostics, missing_fonts, font_substitutes}' "$TMP/$name.json" >&2
    exit 1
  fi
  curl -sS --fail-with-body -F template=@"$template" -F "data=<$data" ${with[@]+"${with[@]}"} -F steps=convert \
    "$SERVICE/v1/render" -o "$TMP/$name.pdf"
}

for template in "$OUT"/*.docx; do
  name="$(basename "$template" .docx)"
  render "$name" "$template" "$OUT/$name.json"
done
# The invoice is the sample the rest of the site uses; samples/make-samples.sh
# builds it. The gallery only needs its picture.
curl -sS --fail-with-body -F template=@public/samples/invoice-template.docx -F "data=<public/samples/invoice.json" \
  -F steps=convert "$SERVICE/v1/render" -o "$TMP/invoice.pdf"

"$PY" -W ignore samples/gallery/pictures.py "$TMP" "$OUT" src/assets/gallery

# Every part of the template language a Word file can use has to be in at
# least one template, and the gallery's index page lists which.
"$PY" -W ignore samples/gallery/coverage.py "$OUT" public/samples/invoice-template.docx \
  src/content/docs/docs/gallery/index.mdx
