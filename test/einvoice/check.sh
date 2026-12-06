#!/usr/bin/env bash
# Makes e-invoices with a running image and checks them: the sample EN 16931
# XML is filled from JSON, embedded through the render pipeline, /v1/convert
# and /v1/pdf/factur-x, and every PDF is validated by veraPDF from
# gotenberg/integration-tools. Orders (Order-X), Peppol UBL invoices with
# their PDF, PDF/A-3u, PDF/A-2u and PDF/UA-2 are checked the same way, and
# XAdES signatures and ASiC-E containers with xmlsec1. Requests that can't
# give a valid result must get a 400. Needs docker, curl and openssl. With
# MUSTANG_JAR set to a Mustang CLI jar (https://www.mustangproject.org/) and
# java, the XML and every invoice are also checked against the EN 16931
# rules. With VALIDATOR_IMAGE set to the image of deploy/einvoice-validator,
# the service checks XML with it.
#
#   test/einvoice/check.sh [image]
#
# Environment: TOOLS_IMAGE, PLATFORM, PORT, MUSTANG_JAR and VALIDATOR_IMAGE
# override the defaults below.
# Exit status is non-zero when any check fails.
set -euo pipefail
cd "$(dirname "$0")/../.."

IMAGE=${1:-rusticdoc:local}
TOOLS_IMAGE=${TOOLS_IMAGE:-gotenberg/integration-tools:latest}
PLATFORM=${PLATFORM:-}
PORT=${PORT:-9037}
MUSTANG_JAR=${MUSTANG_JAR:-}
VALIDATOR_IMAGE=${VALIDATOR_IMAGE:-}
NAME=rusticdoc-einvoice
NET=rusticdoc-einvoice-net
WORK=$(mktemp -d "${TMPDIR:-/tmp}/rusticdoc-einvoice.XXXXXX")
URL=http://127.0.0.1:$PORT
echo "work dir: $WORK"

cp site/public/samples/e-invoice.xml site/public/samples/e-invoice.json \
  site/public/samples/e-invoice-ubl.xml site/public/samples/e-order.xml \
  site/public/samples/e-order.json \
  site/public/samples/invoice-template.docx site/samples/fixtures/a.pdf \
  site/samples/fixtures/report.docx "$WORK/"

# A throwaway signing key, readable by the service's user.
mkdir -p "$WORK/keys"
openssl ecparam -name prime256v1 -genkey -noout -out "$WORK/keys/key.pem" 2>/dev/null
openssl req -new -x509 -key "$WORK/keys/key.pem" -out "$WORK/keys/cert.pem" -days 30 \
  -subj "/CN=rusticdoc e-invoice check" 2>/dev/null
chmod 0644 "$WORK/keys/key.pem" "$WORK/keys/cert.pem"

cleanup() {
  docker rm -f "$NAME" "$NAME-validator" >/dev/null 2>&1 || true
  docker network rm "$NET" >/dev/null 2>&1 || true
}
cleanup
docker network create "$NET" >/dev/null
trap cleanup EXIT
VALIDATOR_ENV=()
if [ -n "$VALIDATOR_IMAGE" ]; then
  docker run -d --name "$NAME-validator" --network "$NET" --network-alias einvoice-validator \
    --read-only --tmpfs /tmp --cap-drop ALL --security-opt no-new-privileges "$VALIDATOR_IMAGE" >/dev/null
  VALIDATOR_ENV=(-e RUSTICDOC_EINVOICE_VALIDATOR_URL=http://einvoice-validator:8080/)
fi
docker run -d --name "$NAME" --network "$NET" --read-only --cap-drop ALL --security-opt no-new-privileges \
  --tmpfs /tmp --tmpfs /home/rusticdoc:uid=1001,gid=1001 \
  -v "$WORK/keys:/keys:ro" -e RUSTICDOC_SIGNING_KEY=/keys/key.pem -e RUSTICDOC_SIGNING_CERT=/keys/cert.pem \
  ${VALIDATOR_ENV[@]+"${VALIDATOR_ENV[@]}"} \
  -p "127.0.0.1:$PORT:9027" "$IMAGE" >/dev/null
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
verapdf() {  # profile description file: veraPDF says PASS for the profile
  local report
  report=$(docker run --rm ${PLATFORM:+--platform "$PLATFORM"} -v "$WORK:/w" \
    --entrypoint /usr/bin/verapdf "$TOOLS_IMAGE" -f "$1" --format text "/w/$3" 2>/dev/null | grep -v '^WARNING' || true)
  if grep -q '^PASS' <<<"$report"; then ok "$2 passes veraPDF $1"; else fail "$2 fails veraPDF $1: $report"; fi
}
pdfa3b() { verapdf 3b "$@"; }
status_is() {  # description status route curl-args...: wants that status
  local desc=$1 want=$2 route=$3
  shift 3
  local status
  status=$(curl -sS -o "$WORK/status.out" -w '%{http_code}' "$@" "$URL$route")
  if [ "$status" = "$want" ]; then ok "$desc"; else fail "$desc: got $status: $(head -c 300 "$WORK/status.out")"; fi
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

echo "== PDF/A-3u with facturxXml, PDF/A-2u, PDF/UA-2"
post a3u.pdf /v1/convert -F files=@report.docx -F facturxXml=@invoice.xml -F pdfa=PDF/A-3u \
  || fail "convert to PDF/A-3u with the XML"
has "PDF/A-3u is declared" a3u.pdf 'pdfaid:conformance>U'
verapdf 3u "PDF/A-3u invoice" a3u.pdf
en16931 "PDF/A-3u invoice" a3u.pdf
post a2u.pdf /v1/convert -F files=@report.docx -F pdfa=PDF/A-2u || fail "convert to PDF/A-2u"
verapdf 2u "PDF/A-2u export" a2u.pdf
printf '<!doctype html><html lang="en"><head><title>Report</title></head><body><h1>Report</h1><p>Sales grew.</p></body></html>' > page.html
post ua2.pdf /v1/convert -F files=@page.html -F pdfua=PDF/UA-2 || fail "convert to PDF/UA-2"
verapdf ua2 "PDF/UA-2 export" ua2.pdf
post ua2a4.pdf /v1/convert -F files=@page.html -F pdfua=PDF/UA-2 -F pdfa=PDF/A-4 \
  || fail "convert to PDF/UA-2 and PDF/A-4"
verapdf ua2 "PDF/UA-2 with PDF/A-4" ua2a4.pdf
verapdf 4 "PDF/A-4 with PDF/UA-2" ua2a4.pdf

echo "== Order-X: fill the order, /v1/convert with orderxXml"
post order.xml /v1/render -F template=@e-order.xml -F "data=<e-order.json" || fail "render the order XML"
en16931 "the filled order" order.xml
post order.pdf /v1/convert -F files=@report.docx -F orderxXml=@order.xml || fail "convert with the order"
has "order-x.xml is embedded" order.pdf order-x.xml
pdfa3b "Order-X output" order.pdf
en16931 "Order-X output" order.pdf

echo "== Peppol UBL: one render request, convert,ubl"
post ubl.xml /v1/render -F template=@invoice-template.docx -F ublTemplate=@e-invoice-ubl.xml \
  -F "data=<e-invoice.json" -F steps=convert,ubl || fail "render the UBL invoice"
has "the PDF is attached" ubl.xml 'mimeCode="application/pdf"'
en16931 "UBL invoice with its PDF" ubl.xml

echo "== XAdES and ASiC-E"
post ubl-signed.xml /v1/render -F template=@invoice-template.docx -F ublTemplate=@e-invoice-ubl.xml \
  -F "data=<e-invoice.json" -F steps=convert,ubl,sign || fail "render and sign the UBL invoice"
has "the signature is in the UBL extension" ubl-signed.xml '<sac:SignatureInformation><ds:Signature '
en16931 "signed UBL invoice" ubl-signed.xml
post xml-signed.xml /v1/xml/sign -F files=@ubl.xml || fail "sign the UBL invoice"
post invoice.asice /v1/xml/asic -F files=@invoice.xml -F files=@render.pdf || fail "make an ASiC-E container"
mkdir -p asic && (cd asic && unzip -qo ../invoice.asice && cp META-INF/signatures001.xml signatures.xml)
XMLSEC=$(docker run --rm -v "$WORK:/w" -w /w alpine:3.21 sh -c '
  apk add -q xmlsec >/dev/null 2>&1
  check() { xmlsec1 --verify --insecure --enabled-key-data x509 \
    --id-attr:Id "http://uri.etsi.org/01903/v1.3.2#:SignedProperties" "$1" >/dev/null 2>&1 \
    && echo "ok $1" || echo "FAIL $1"; }
  check ubl-signed.xml; check xml-signed.xml; cd asic && check signatures.xml')
while read -r verdict file; do
  if [ "$verdict" = ok ]; then ok "xmlsec1 verifies $file"; else fail "xmlsec1 rejects $file"; fi
done <<<"$XMLSEC"

if [ -n "$VALIDATOR_IMAGE" ]; then
  echo "== EN 16931 validator"
  sed 's/<ram:GrandTotalAmount>439.23/<ram:GrandTotalAmount>999.99/' invoice.xml > bad.xml
  post verdict.json /v1/xml/validate -F files=@invoice.xml && has "the invoice passes" verdict.json '"valid":true' \
    || fail "validate the invoice"
  post verdict.json /v1/xml/validate -F files=@bad.xml && has "a wrong total fails with BR-CO-15" verdict.json 'BR-CO-15' \
    || fail "validate the wrong invoice"
  post verdict.json /v1/xml/validate -F files=@render.pdf && has "the hybrid PDF passes" verdict.json '"valid":true' \
    || fail "validate the hybrid PDF"
  status_is "validateXml refuses the wrong invoice with a 422" 422 /v1/render \
    -F template=@invoice-template.docx -F "data=<e-invoice.json" -F steps=convert,factur-x \
    -F facturxXml=@bad.xml -F validateXml=true
  status_is "validateXml lets the right one through" 200 /v1/render \
    -F template=@invoice-template.docx -F "data=<e-invoice.json" -F steps=convert,ubl \
    -F ublTemplate=@e-invoice-ubl.xml -F validateXml=true
fi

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
refused "flatten after ubl" /v1/render -F template=@invoice-template.docx \
  -F "data=<e-invoice.json" -F steps=convert,ubl,flatten -F ublTemplate=@e-invoice-ubl.xml
refused "factur-x and order-x together" /v1/convert -F files=@report.docx \
  -F facturxXml=@invoice.xml -F orderxXml=@order.xml
refused "PDF/UA-2 with PDF/A-3b" /v1/convert -F files=@page.html -F pdfua=PDF/UA-2 -F pdfa=PDF/A-3b
refused "a CII invoice on /v1/xml/sign" /v1/xml/sign -F files=@invoice.xml

[ "$FAILED" = 0 ] && echo "all checks passed" || echo "some checks failed"
exit "$FAILED"
