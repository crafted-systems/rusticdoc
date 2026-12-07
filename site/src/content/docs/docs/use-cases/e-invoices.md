---
title: Make e-invoices with Factur-X, ZUGFeRD, XRechnung and Peppol
description: Fill EN 16931 invoice XML from JSON, embed it in a PDF/A-3 or attach the PDF to a Peppol UBL invoice, check it against EN 16931 and sign it.
sidebar:
  order: 2
---

An e-invoice carries its data as structured XML that the buyer's software reads, so nobody has to type it in again. EN 16931 is the European standard for that data. It has two syntaxes, CII and UBL. rusticdoc makes three kinds of e-invoice from it:

- **The XML on its own.** You fill an XML template from JSON. An XRechnung invoice in CII syntax is made this way.
- **A hybrid PDF.** The CII XML goes inside a PDF/A-3 invoice that people can read. Factur-X and ZUGFeRD 2 are the same format under two names.
- **A UBL invoice with its PDF.** The PDF goes inside the UBL XML, as [Peppol BIS Billing 3.0](#peppol-and-ubl) invoices carry it.

Purchase orders work the same way, with [Order-X](#orders-with-order-x).

You fill both from the same JSON, so the PDF and the XML can't disagree. When they do, the XML is the invoice that counts.

## Fill the invoice XML

The [sample XML template](/samples/e-invoice.xml) is an EN 16931 invoice in CII syntax, with tags where the values go. Values are escaped for XML, so a `&` in a name can't break the file. The template works out the line totals, the tax and the grand total itself, with amounts written to two decimal places:

```text
{%- set ns = namespace(net=0) %}
{%- for item in items %}{% set ns.net = ns.net + (item.qty * item.price) | round(2) %}{% endfor %}
{%- set tax = (ns.net * vat_rate / 100) | round(2) %}
...
<ram:IssueDateTime>
  <udt:DateTimeString format="102">{{ issued | date("%Y%m%d") }}</udt:DateTimeString>
</ram:IssueDateTime>
...
<ram:GrandTotalAmount>{{ "%.2f" | format(ns.net + tax) }}</ram:GrandTotalAmount>
```

The [sample data](/samples/e-invoice.json) has the seller's VAT number and bank account, the buyer, the dates, the VAT rate and the lines. Send them both, with no steps, and you get the filled XML back:

```bash test
curl -F template=@e-invoice.xml -F "data=<e-invoice.json" \
  http://localhost:9027/v1/render -o invoice.xml
grep -o '<ram:GrandTotalAmount>439.23</ram:GrandTotalAmount>' invoice.xml
```

That file is already an e-invoice to send by itself. The template is a starting point: add the fields your buyers ask for, such as a purchase order reference, a contact or allowances.

## Embed it in the PDF

One request makes the whole invoice. Send the XML template as `facturxTemplate` next to the document template, and both are filled from the same `data`. The steps then convert the document to PDF and embed the XML in it:

```bash test
curl -F template=@invoice.docx -F facturxTemplate=@e-invoice.xml \
  -F "data=<e-invoice.json" -F steps=convert,factur-x \
  http://localhost:9027/v1/render -o INV-2041.pdf
grep -aqE 'pdfaid:part(>|=")3' INV-2041.pdf
grep -aq factur-x.xml INV-2041.pdf
```

A `convert` to PDF that a `factur-x` step follows exports PDF/A-3b, which a Factur-X invoice must be, so you don't ask for PDF/A yourself. The Word template is the one from [Generate invoices](/docs/use-cases/invoices/). LibreOffice writes PDF/A, so an HTML template is laid out by LibreOffice here, not Fagus. See [PDF/UA and PDF/A](/docs/guides/html/#pdfua-and-pdfa). The result is a PDF/A-3b with `factur-x.xml` attached as the alternative form of its content, and the Factur-X metadata that tells software where to look.

When the XML is made somewhere else, send it filled as `facturxXml` in place of `facturxTemplate`. That's also the field for `/v1/convert`, which does the same for a document you already have. With `facturxXml`, the PDF it makes is PDF/A-3b:

```bash test
curl -F template=@e-invoice.xml -F "data=<e-invoice.json" \
  http://localhost:9027/v1/render -o invoice.xml
curl -F files=@report.docx -F facturxXml=@invoice.xml \
  http://localhost:9027/v1/convert -o report.pdf
grep -aq factur-x.xml report.pdf
```

A PDF made somewhere else goes to [`/v1/pdf/factur-x`](/docs/guides/pdf-operations/#post-v1pdffactur-x), which needs it to be PDF/A-3 already. [`/v1/pdf/convert`](/docs/guides/convert/) with `pdfa=PDF/A-3b` makes one:

```bash test
curl -F template=@e-invoice.xml -F "data=<e-invoice.json" \
  http://localhost:9027/v1/render -o invoice.xml
curl -F files=@a.pdf -F pdfa=PDF/A-3b \
  http://localhost:9027/v1/pdf/convert -o a3.pdf
curl -F files=@a3.pdf -F files=@invoice.xml \
  http://localhost:9027/v1/pdf/factur-x -o invoice.pdf
grep -aq factur-x.xml invoice.pdf
```

The CLI has the same operation, for scripts and CI:

```bash
rusticdoc pdf facturx a3.pdf --xml invoice.xml --profile EN16931 -o invoice.pdf
```

## Peppol and UBL

Peppol is the network many countries use to send e-invoices between businesses and to the public sector. A Peppol invoice is UBL 2.1 XML that follows the Peppol BIS Billing 3.0 rules. It can carry the PDF that people read, as an attachment in the XML.

The [sample UBL template](/samples/e-invoice-ubl.xml) is a Peppol invoice, filled from the same [sample data](/samples/e-invoice.json). The data adds what Peppol asks for: each party's Peppol ID, and the buyer reference. Send it as `ublTemplate`, and put a `ubl` step after `convert`:

```bash test
curl -F template=@invoice.docx -F ublTemplate=@e-invoice-ubl.xml \
  -F "data=<e-invoice.json" -F steps=convert,ubl \
  http://localhost:9027/v1/render -o INV-2041.xml
grep -q 'mimeCode="application/pdf"' INV-2041.xml
grep -o '<cbc:PayableAmount currencyID="EUR">439.23</cbc:PayableAmount>' INV-2041.xml
```

The `ubl` step turns the result around: what comes back is the UBL invoice, with the PDF in an `AdditionalDocumentReference` under the invoice number. Only `sign` may follow it. The PDF needs no PDF/A level. When the XML is made somewhere else, send it filled as `ublXml`. A credit note works too. The `x-page-count` header gives the pages of the PDF inside, as it would for the PDF on its own, and adds the pages of any PDF your XML already carried.

Your access point sends the invoice on the Peppol network. It also checks the Peppol rules, which go further than EN 16931, such as the format of the Peppol IDs.

## Orders with Order-X

Order-X is Factur-X for purchase orders: the order XML, in CII syntax, inside a PDF/A-3 order. The [sample order template](/samples/e-order.xml) is a `COMFORT` order filled from the [sample order data](/samples/e-order.json). Send the XML as `orderxXml`, or the template as `orderxTemplate`, with an `order-x` step:

```bash test
curl -F template=@e-order.xml -F "data=<e-order.json" \
  http://localhost:9027/v1/render -o order.xml
curl -F files=@report.docx -F orderxXml=@order.xml \
  http://localhost:9027/v1/convert -o order.pdf
grep -aq order-x.xml order.pdf
```

`orderxProfile` is `BASIC`, `COMFORT` (the default) or `EXTENDED`, and has to match the guideline ID in the XML. `orderxDocumentType` is `ORDER` (the default), `ORDER_CHANGE` or `ORDER_RESPONSE`. Order-X keeps the same rules as Factur-X. A PDF holds one invoice or one order, so `factur-x` and `order-x` don't go in one request.

## Profiles

`facturxConformanceLevel` on the render and convert routes, and `profile` on `/v1/pdf/factur-x`, says which profile the XML follows. It's written into the PDF's metadata, so it has to match the XML's own guideline ID.

| Profile | Guideline ID in the XML | What it holds |
|---|---|---|
| `MINIMUM` | `urn:factur-x.eu:1p0:minimum` | The totals and the parties, with no lines. Not a full EN 16931 invoice |
| `BASIC_WL` | `urn:factur-x.eu:1p0:basicwl` | Adds payment details and tax, still with no lines. Not a full EN 16931 invoice |
| `BASIC` | `urn:cen.eu:en16931:2017#compliant#urn:factur-x.eu:1p0:basic` | A subset of EN 16931, with lines |
| `EN16931` | `urn:cen.eu:en16931:2017` | All of EN 16931. The default, and what the sample template writes |
| `EXTENDED` | `urn:cen.eu:en16931:2017#conformant#urn:factur-x.eu:1p0:extended` | EN 16931 plus fields for complex invoices |
| `XRECHNUNG` | `urn:cen.eu:en16931:2017#compliant#urn:xeinkauf.de:kosit:xrechnung_3.0` | EN 16931 with the XRechnung rules, which ask for a buyer reference, a seller contact and electronic addresses. Embedded as `xrechnung.xml` |

Many buyers only accept an invoice with lines, so prefer `EN16931` unless you know the buyer wants another profile.

## Rules the service keeps

A hybrid invoice that isn't PDF/A-3 is refused by validators, so rusticdoc refuses to make one, with a `400` that says what to change:

- `factur-x` or `order-x` on a PDF that isn't PDF/A-3. Convert first, or put `convert` before the step.
- A `pdfa` level other than `PDF/A-3b` or `PDF/A-3u` with `factur-x` or `order-x`.
- `convert`, `pdfa`, `pdfua` or `encrypt` after `factur-x` or `order-x`. A conversion would drop the XML, and PDF/A forbids encryption.
- Any step but `sign` after `ubl`, whose result is XML.

A `sign` step may follow `factur-x`. The signature is added after the invoice, which stays as it was.

`PDF/A-3u` also works, for a buyer who asks for it. It promises that all the text maps to Unicode, so it can be searched and copied. rusticdoc checks that every font in the export has that mapping before it says so.

## Check against EN 16931

rusticdoc checks that the PDF can carry the invoice. The EN 16931 rules, such as a VAT number that must be there or totals that must add up, are checked by a validator that you run next to the service. Name it with `RUSTICDOC_EINVOICE_VALIDATOR_URL`. The service posts each document to that URL and reads the answer by its status:

| Status | Means |
|---|---|
| `2xx` | The document passes |
| `406` or `422` | It fails, and the body is the report |
| Anything else | The check couldn't be made, and the request gets a `502` |

That's how the [KoSIT validator](https://github.com/itplr-kosit/validator) answers in daemon mode, so you can point the service at one. rusticdoc also ships a small validator built on [Mustang](https://www.mustangproject.org/). It checks CII and UBL invoices, Order-X orders and hybrid PDFs. Build it and start it with the service:

```bash
docker build -t rusticdoc-einvoice-validator:local deploy/einvoice-validator
RUSTICDOC_EINVOICE_VALIDATOR_URL=http://einvoice-validator:8080/ \
  docker compose -f deploy/compose.yaml --profile einvoice up -d
```

With a validator in place, `validateXml=true` checks the XML that `factur-x`, `order-x` and `ubl` embed before any work is done. An invoice that fails gets a `422`, with the validator's report in the message:

```bash
curl -F template=@invoice.docx -F facturxTemplate=@e-invoice.xml \
  -F "data=<e-invoice.json" -F steps=convert,factur-x -F validateXml=true \
  http://localhost:9027/v1/render -o INV-2041.pdf
```

`RUSTICDOC_EINVOICE_VALIDATOR_REQUIRED=true` checks every one, asked or not. `/v1/xml/validate` checks one file and returns the verdict, without making anything:

```bash
curl -F files=@invoice.xml http://localhost:9027/v1/xml/validate
```

```json
{"valid": false, "report": "<validation>...[BR-CO-15]-Invoice total amount with VAT (BT-112) = ..."}
```

Test your templates in CI as well, before a customer sees them:

- Fill each template with sample data from each case you have, such as a credit note, a zero-rated line or a discount, and check the result with `/v1/xml/validate`.
- Run each PDF through [veraPDF](https://verapdf.org/) with `-f 3b`.

`rusticdoc validate` finds tags in the template that the data can't fill. See [validate a template](/docs/templates/validate/).

## Sign the invoice

Some buyers and networks ask for a signed invoice. A PDF invoice takes a PAdES signature with a [`sign` step](/docs/guides/pdf-operations/#post-v1pdfsign). The signature is added after the invoice, so the XML inside stays as it was.

XML takes an XAdES signature with the same key. The operator sets that key up with `RUSTICDOC_SIGNING_KEY` and `RUSTICDOC_SIGNING_CERT`. In a UBL invoice, the signature goes in the signature extension that UBL defines for it, so `sign` after `ubl` makes a signed UBL invoice in the same request:

```bash
curl -F template=@invoice.docx -F ublTemplate=@e-invoice-ubl.xml \
  -F "data=<e-invoice.json" -F steps=convert,ubl,sign -F level=b-t \
  http://localhost:9027/v1/render -o INV-2041.xml
```

`/v1/xml/sign` signs one XML file. `level` is `b-b`, or `b-t` for a signature with a timestamp from the service's timestamp authority. A CII invoice or Order-X order has no place for a signature in its XML. Put it in an ASiC-E container instead. That's a ZIP with one XAdES signature over every file in it, so the XML and its PDF can go in together:

```bash
curl -F files=@invoice.xml -F files=@INV-2041.pdf -F level=b-t \
  http://localhost:9027/v1/xml/asic -o INV-2041.asice
```

## Next

- [Generate invoices](/docs/use-cases/invoices/) covers the Word template, totals and batches.
- [Calculations](/docs/templates/calculations/) covers tax, rounding and due dates.
- [The pipeline](/docs/guides/pipeline/#steps) lists every step and its fields.
- [Configuration](/docs/reference/configuration/) covers the validator and signing settings.
