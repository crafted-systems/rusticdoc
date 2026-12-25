#!/usr/bin/env bash
# Rebuilds the template gallery: the Word and Excel templates, the file each
# template makes and the picture the site shows of it, using a running
# service. Every Word and Excel template has to validate with no finding and
# no missing font. Needs curl, jq, python-docx, openpyxl and pymupdf, and
# SERVICE set if the service is not on localhost:9027.
#
# The e-invoices are checked against EN 16931 when the service has a
# validator (RUSTICDOC_EINVOICE_VALIDATOR_URL, see deploy/einvoice-validator),
# and their PDFs against PDF/A-3b when TOOLS_IMAGE names an image with
# veraPDF, as test/einvoice/check.sh uses. Without them the script says what
# it did not check.
#
# A PDF carries the time it was made, so two runs never give the same bytes.
# A result and its picture are replaced only when a page looks different,
# which leaves `git status` clean when a new release draws every template as
# before.
set -euo pipefail
cd "$(dirname "$0")/../.."
SERVICE="${SERVICE:-http://localhost:9027}"
PY="${PYTHON:-python3}"
TOOLS_IMAGE="${TOOLS_IMAGE:-}"
OUT=public/samples/gallery
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
# Results to publish, PDFs drawn only for their picture, and reports.
mkdir "$TMP/keep" "$TMP/look" "$TMP/check"

"$PY" samples/gallery/build.py "$OUT"

post() { curl -sS --fail-with-body "$@"; }

parts() { # name: sets WITH to what goes with a template besides its data
  WITH=()
  local partial
  # Partials sit beside the template as <name>.<partial>.txt, and its fonts as <name>.fonts.zip.
  for partial in "$OUT/$1".*.txt; do
    [ -e "$partial" ] && WITH+=(-F "partials=@$partial")
  done
  [ -e "$OUT/$1.fonts.zip" ] && WITH+=(-F "fontLibrary=@$OUT/$1.fonts.zip")
  return 0
}

validate() { # name, template: stops unless the template validates with no finding
  local name="$1" template="$2"
  parts "$name"
  post -F template=@"$template" -F "data=<$OUT/$name.json" ${WITH[@]+"${WITH[@]}"} \
    "$SERVICE/v1/templates/validate" -o "$TMP/check/$name.json"
  if ! jq -e '.ok and .diagnostics == [] and .missing_fonts == [] and .font_substitutes == []' \
      "$TMP/check/$name.json" > /dev/null; then
    echo "$name does not validate cleanly:" >&2
    jq '{error, diagnostics, missing_fonts, font_substitutes}' "$TMP/check/$name.json" >&2
    exit 1
  fi
}

render() { # name, template, result, more fields: fills the template with its data
  local name="$1" template="$2" result="$3"
  shift 3
  parts "$name"
  post -F template=@"$template" -F "data=<$OUT/$name.json" ${WITH[@]+"${WITH[@]}"} "$@" \
    "$SERVICE/v1/render" -o "$result"
}

en16931() { # file: the service's validator has to pass it, when there is one
  local status
  status="$(curl -sS -o "$TMP/check/verdict.json" -w '%{http_code}' -F files=@"$1" "$SERVICE/v1/xml/validate")"
  if [ "$status" != 200 ]; then
    echo "$(basename "$1"): not checked against EN 16931, the service has no validator"
  elif jq -e '.valid' "$TMP/check/verdict.json" > /dev/null; then
    echo "$(basename "$1"): passes EN 16931"
  else
    echo "$(basename "$1") fails EN 16931:" >&2
    jq -r '.report' "$TMP/check/verdict.json" >&2
    exit 1
  fi
}

pdfa3b() { # file: veraPDF has to pass it, when TOOLS_IMAGE is set
  local report
  if [ -z "$TOOLS_IMAGE" ]; then
    echo "$(basename "$1"): not checked against PDF/A-3b, TOOLS_IMAGE is not set"
    return 0
  fi
  report="$(docker run --rm ${PLATFORM:+--platform "$PLATFORM"} -v "$(dirname "$1"):/w:ro" \
    --entrypoint /usr/bin/verapdf "$TOOLS_IMAGE" -f 3b --format text "/w/$(basename "$1")" 2> /dev/null \
    | grep -v '^WARNING' || true)"
  if grep -q '^PASS' <<< "$report"; then
    echo "$(basename "$1"): passes PDF/A-3b"
  else
    echo "$(basename "$1") fails PDF/A-3b: $report" >&2
    exit 1
  fi
}

# Word templates. Most become a PDF; the e-invoices also carry or become XML.
for template in "$OUT"/*.docx; do
  name="$(basename "$template" .docx)"
  validate "$name" "$template"
  case "$name" in
    factur-x-invoice)
      # The XML template is filled from the same data and embedded: a PDF/A-3b with factur-x.xml inside.
      render "$name" "$template" "$TMP/keep/$name.pdf" -F facturxTemplate=@"$OUT/$name.xml" -F steps=convert,factur-x
      en16931 "$TMP/keep/$name.pdf"; pdfa3b "$TMP/keep/$name.pdf" ;;
    xrechnung-invoice)
      # The XML on its own is the XRechnung. The PDF carries the same XML, as xrechnung.xml.
      render "$name" "$OUT/$name.xml" "$TMP/keep/$name.filled.xml"
      render "$name" "$template" "$TMP/keep/$name.pdf" -F facturxTemplate=@"$OUT/$name.xml" \
        -F facturxConformanceLevel=XRECHNUNG -F steps=convert,factur-x
      en16931 "$TMP/keep/$name.filled.xml"; en16931 "$TMP/keep/$name.pdf"; pdfa3b "$TMP/keep/$name.pdf" ;;
    peppol-invoice)
      # The UBL invoice holds the PDF. The PDF by itself is drawn for the picture and kept beside it.
      render "$name" "$template" "$TMP/keep/$name.filled.xml" -F ublTemplate=@"$OUT/$name.xml" -F steps=convert,ubl
      render "$name" "$template" "$TMP/keep/$name.pdf" -F steps=convert
      en16931 "$TMP/keep/$name.filled.xml" ;;
    *)
      render "$name" "$template" "$TMP/keep/$name.pdf" -F steps=convert ;;
  esac
done
# What the gift voucher looks like when its fonts don't come with the request.
post -F template=@"$OUT/gift-voucher.docx" -F "data=<$OUT/gift-voucher.json" -F steps=convert \
  "$SERVICE/v1/render" -o "$TMP/look/gift-voucher-without-fonts.pdf"

# The Excel template: the filled workbook is the result, and its PDF is the picture.
validate timesheet "$OUT/timesheet.xlsx"
render timesheet "$OUT/timesheet.xlsx" "$TMP/keep/timesheet.filled.xlsx"
render timesheet "$OUT/timesheet.xlsx" "$TMP/keep/timesheet.pdf" -F steps=convert

# The HTML report, laid out by Fagus. Its stylesheet, pictures and fonts are assets of the request.
REPORT=(-F assets=@"$OUT/sales-report.css" -F assets=@"$OUT/sales-report-logo.svg"
  -F assets=@"$OUT/sales-report-leaves.svg" -F assets=@"$OUT/Arvo-Bold.ttf"
  -F assets=@"$OUT/AtkinsonHyperlegible-Regular.ttf" -F assets=@"$OUT/AtkinsonHyperlegible-Bold.ttf")
render sales-report "$OUT/sales-report.html" "$TMP/keep/sales-report.pdf" "${REPORT[@]}" -F steps=convert

# The HTML email. The same page on paper of its own size is the picture.
MAIL=(-F assets=@"$OUT/order-confirmation-logo.png" -F steps=convert)
render order-confirmation "$OUT/order-confirmation.html" "$TMP/keep/order-confirmation.eml" "${MAIL[@]}" -F to=eml
render order-confirmation "$OUT/order-confirmation.html" "$TMP/look/order-confirmation.pdf" "${MAIL[@]}" \
  -F "paperSize=176mm 200mm" -F margin=0

# The invoice is the sample the rest of the site uses; samples/make-samples.sh
# builds it. The gallery only needs its picture.
post -F template=@public/samples/invoice-template.docx -F "data=<public/samples/invoice.json" \
  -F steps=convert "$SERVICE/v1/render" -o "$TMP/look/invoice.pdf"

"$PY" -W ignore samples/gallery/pictures.py "$TMP/keep" "$TMP/look" "$OUT" src/assets/gallery

# Every part of the template language has to be in at least one template, and
# the gallery's index page lists which.
"$PY" -W ignore samples/gallery/coverage.py "$OUT" public/samples/invoice-template.docx \
  src/content/docs/docs/gallery/index.mdx
