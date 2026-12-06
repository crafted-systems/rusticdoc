#!/usr/bin/env bash
# Makes e-invoices with a running image and checks them: the sample EN 16931
# XML is filled from JSON, embedded through the render pipeline, /v1/convert
# and /v1/pdf/factur-x, and every PDF is validated as PDF/A-3b by veraPDF from
# gotenberg/integration-tools. Requests that can't give a valid invoice must
# get a 400. Needs docker and curl. With MUSTANG_JAR set to a Mustang CLI jar
# (https://www.mustangproject.org/) and java, the XML and every PDF are also
# checked against the EN 16931 rules.
#
#   test/einvoice/check.sh [image]
#
# Environment: TOOLS_IMAGE, PLATFORM, PORT and MUSTANG_JAR override the
# defaults below.
# Exit status is non-zero when any check fails.
set -euo pipefail
cd "$(dirname "$0")/../.."

IMAGE=${1:-rusticdoc:local}
TOOLS_IMAGE=${TOOLS_IMAGE:-gotenberg/integration-tools:latest}
PLATFORM=${PLATFORM:-}
PORT=${PORT:-9037}
MUSTANG_JAR=${MUSTANG_JAR:-}
NAME=rusticdoc-einvoice
WORK=$(mktemp -d "${TMPDIR:-/tmp}/rusticdoc-einvoice.XXXXXX")
URL=http://127.0.0.1:$PORT
echo "work dir: $WORK"

cp site/public/samples/e-invoice.xml site/public/samples/e-invoice.json \
  site/public/samples/invoice-template.docx site/samples/fixtures/a.pdf \
  site/samples/fixtures/report.docx "$WORK/"

docker rm -f "$NAME" >/dev/null 2>&1 || true
docker run -d --name "$NAME" --read-only --cap-drop ALL --security-opt no-new-privileges \
  --tmpfs /tmp --tmpfs /home/rusticdoc:uid=1001,gid=1001 \
  -p "127.0.0.1:$PORT:9027" "$IMAGE" >/dev/null
trap 'docker rm -f "$NAME" >/dev/null 2>&1 || true' EXIT
for _ in $(seq 60); do
  curl -sf "$URL/ready" >/dev/null && break
  sleep 1
done

FAILED=0
ok() { echo "  ok   $1"; }
fail() { echo "  FAIL $1"; FAILED=1; }
post() {  # output route curl-args...: fails the check on any status but 200
  local out=$1 route=$2
  shift 2
  local status
  status=$(curl -sS -o "$WORK/$out" -w '%{http_code}' "$@" "$URL$route")
  [ "$status" = 200 ] || { echo "       $route gave $status: $(head -c 300 "$WORK/$out")"; return 1; }
}
refused() {  # description route curl-args...: wants a 400
  local desc=$1 route=$2
  shift 2
  local status
  status=$(curl -sS -o "$WORK/refused.json" -w '%{http_code}' "$@" "$URL$route")
  if [ "$status" = 400 ]; then ok "$desc ($(head -c 120 "$WORK/refused.json"))"; else fail "$desc: got $status"; fi
}
pdfa3b() {  # description file: veraPDF says PASS for PDF/A-3b
  local report
  report=$(docker run --rm ${PLATFORM:+--platform "$PLATFORM"} -v "$WORK:/w" \
    --entrypoint /usr/bin/verapdf "$TOOLS_IMAGE" -f 3b --format text "/w/$2" 2>/dev/null | grep -v '^WARNING' || true)
  if grep -q '^PASS' <<<"$report"; then ok "$1 passes veraPDF 3b"; else fail "$1 fails veraPDF 3b: $report"; fi
}
en16931() {  # description file: Mustang says valid, when MUSTANG_JAR is set
  [ -n "$MUSTANG_JAR" ] || return 0
  local report
  report=$(java -jar "$MUSTANG_JAR" --action validate --source "$WORK/$2" --no-notices 2>/dev/null || true)
  if grep -q '^  <summary status="valid"/>' <<<"$report"; then ok "$1 passes Mustang"; else fail "$1 fails Mustang: $(sed -n '/<validation/,$p' <<<"$report" | head -40)"; fi
}
has() {  # description file text
  if grep -aq "$3" "$WORK/$2"; then ok "$1"; else fail "$1"; fi
}

cd "$WORK"
echo "== fill the XML"
post invoice.xml /v1/render -F template=@e-invoice.xml -F "data=<e-invoice.json" \
  && has "grand total is 439.23" invoice.xml '<ram:GrandTotalAmount>439.23<' \
  || fail "render the XML"
en16931 "the filled XML" invoice.xml

echo "== one render request: facturxTemplate, convert,factur-x"
post render.pdf /v1/render -F template=@invoice-template.docx -F facturxTemplate=@e-invoice.xml \
  -F "data=<e-invoice.json" -F steps=convert,factur-x || fail "render the hybrid PDF"
has "factur-x.xml is embedded" render.pdf factur-x.xml
has "conformance level EN 16931" render.pdf 'EN 16931'
pdfa3b "render pipeline output" render.pdf
en16931 "render pipeline output" render.pdf

echo "== /v1/convert with facturxXml, XRECHNUNG"
post convert.pdf /v1/convert -F files=@report.docx -F facturxXml=@invoice.xml \
  -F facturxConformanceLevel=XRECHNUNG || fail "convert with the XML"
has "xrechnung.xml is embedded" convert.pdf xrechnung.xml
pdfa3b "/v1/convert output" convert.pdf
en16931 "/v1/convert output" convert.pdf

echo "== /v1/convert merging two documents, with facturxXml"
post merged.pdf /v1/convert -F files=@report.docx -F files=@invoice-template.docx \
  -F merge=true -F facturxXml=@invoice.xml || fail "merge with the XML"
has "factur-x.xml is embedded" merged.pdf factur-x.xml
pdfa3b "merged output" merged.pdf
en16931 "merged output" merged.pdf

echo "== /v1/pdf/convert to PDF/A-3b, then /v1/pdf/factur-x"
post a3.pdf /v1/pdf/convert -F files=@a.pdf -F pdfa=PDF/A-3b || fail "export PDF/A-3b"
post embedded.pdf /v1/pdf/factur-x -F files=@a3.pdf -F files=@invoice.xml \
  || fail "embed in the PDF/A-3b"
pdfa3b "/v1/pdf/factur-x output" embedded.pdf
en16931 "/v1/pdf/factur-x output" embedded.pdf

echo "== refused"
refused "a plain PDF on /v1/pdf/factur-x" /v1/pdf/factur-x -F files=@a.pdf -F files=@invoice.xml
refused "PDF/A-2b with facturxXml on /v1/convert" /v1/convert -F files=@report.docx \
  -F pdfa=PDF/A-2b -F facturxXml=@invoice.xml
refused "a password with facturxXml on /v1/convert" /v1/convert -F files=@report.docx \
  -F userPassword=secret -F facturxXml=@invoice.xml
refused "convert after factur-x" /v1/render -F template=@invoice-template.docx \
  -F "data=<e-invoice.json" -F steps=factur-x,convert -F facturxXml=@invoice.xml
refused "facturxXml and facturxTemplate together" /v1/render -F template=@invoice-template.docx \
  -F "data=<e-invoice.json" -F steps=convert,factur-x -F facturxXml=@invoice.xml \
  -F facturxTemplate=@e-invoice.xml

[ "$FAILED" = 0 ] && echo "all checks passed" || echo "some checks failed"
exit "$FAILED"
