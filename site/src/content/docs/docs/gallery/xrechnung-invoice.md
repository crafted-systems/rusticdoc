---
title: XRechnung invoice template
seoTitle: "XRechnung invoice template: the XML, and a PDF that carries it"
description: A German invoice to a public authority as an XML template in CII syntax and a Word template, filled from one JSON file. The result is an XRechnung 3.0 XML file, and a PDF/A-3b with the same XML inside.
sidebar:
  order: 16
  label: XRechnung invoice
---

An invoice from a building services firm in Leipzig to a town council. German public buyers take invoices as XRechnung: XML that follows EN 16931 and the German rules on top of it, with no page at all. The XML template here makes that file, in CII syntax.

The same data also fills a Word template, for a PDF a person can read. With the profile set to `XRECHNUNG`, the PDF carries the XML inside it as `xrechnung.xml`.

![A German invoice from a building services firm to a town council, with three lines, VAT at 19%, a Leitweg-ID as the buyer's reference and a note that the data is attached as xrechnung.xml](../../../../assets/gallery/xrechnung-invoice.png)

## Download

| File | What it is |
|---|---|
| [xrechnung-invoice.xml](/samples/gallery/xrechnung-invoice.xml) | The XML template, in CII syntax |
| [xrechnung-invoice.docx](/samples/gallery/xrechnung-invoice.docx) | The Word template of the page |
| [xrechnung-invoice.json](/samples/gallery/xrechnung-invoice.json) | The data that fills both |
| [xrechnung-invoice.filled.xml](/samples/gallery/xrechnung-invoice.filled.xml) | The first result: an **XRechnung 3.0** invoice in CII syntax (guideline `urn:cen.eu:en16931:2017#compliant#urn:xeinkauf.de:kosit:xrechnung_3.0`) |
| [xrechnung-invoice.pdf](/samples/gallery/xrechnung-invoice.pdf) | The second result: a PDF/A-3b with that XML inside as `xrechnung.xml`, in the Factur-X profile **XRECHNUNG** |

Both results were made by rusticdoc 0.10.3. The [Mustang validator](/docs/use-cases/e-invoices/#check-against-en-16931) the repository's tests use passes the XML file and the XML inside the PDF against EN 16931 with its XRechnung 3.0 profile, and [veraPDF](https://verapdf.org/) passes the PDF as PDF/A-3b. The files were not run through the [KoSIT validator](https://github.com/itplr-kosit/validator), which is the reference for XRechnung, so run yours through it before a buyer does.

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/xrechnung-invoice.xml
curl -O https://rusticdoc.com/samples/gallery/xrechnung-invoice.docx
curl -O https://rusticdoc.com/samples/gallery/xrechnung-invoice.json
```

The XRechnung by itself is the XML template filled, with no steps. On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@xrechnung-invoice.xml -F "data=<xrechnung-invoice.json" \
  -o RE-2026-0412.xml
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@xrechnung-invoice.xml -F "data=<xrechnung-invoice.json" \
  http://localhost:9027/v1/render -o RE-2026-0412.xml
grep -o 'xrechnung_3.0' RE-2026-0412.xml
grep -o '<ram:GrandTotalAmount>1154.30</ram:GrandTotalAmount>' RE-2026-0412.xml
```

For the PDF that carries it, send the Word template as `template`, the XML template as `facturxTemplate`, and name the profile:

```bash test
curl -F template=@xrechnung-invoice.docx \
  -F facturxTemplate=@xrechnung-invoice.xml \
  -F "data=<xrechnung-invoice.json" \
  -F steps=convert,factur-x -F facturxConformanceLevel=XRECHNUNG \
  http://localhost:9027/v1/render -o RE-2026-0412.pdf
grep -aqE 'pdfaid:part(>|=")3' RE-2026-0412.pdf
grep -aq xrechnung.xml RE-2026-0412.pdf
```

The same fields work on rusticdoc Cloud, at `https://api.rusticdoc.com/v1/render` with your key.

## What XRechnung adds

The XML is the [Factur-X invoice](/docs/gallery/factur-x-invoice/)'s with a different guideline ID and four more things, which the XRechnung rules ask for:

```text wrap
<ram:BuyerReference>{{ buyer_reference }}</ram:BuyerReference>
```

The buyer's reference is its **Leitweg-ID**, the number that routes the invoice inside the public administration. The buyer gives it to you. The one in the sample, `14999000-HBA01-35`, is invented and has valid check digits.

```text wrap
<ram:URIID schemeID="EM">{{ seller.email }}</ram:URIID>
```

Each party has an electronic address. Scheme `EM` is an email address, and both the seller and the buyer have one in the data.

```text wrap
<ram:DefinedTradeContact>
  <ram:PersonName>{{ seller.contact.name }}</ram:PersonName>
```

The seller names a contact with a telephone number and an email address.

```text wrap
<ram:SpecifiedTradePaymentTerms>
  <ram:Description>{{ payment_terms }}</ram:Description>
```

The payment terms are written out, and the payment itself is a credit transfer to the seller's IBAN.

## What the templates use

```text wrap
{%- set sum = namespace(net=0) %}
{%- for item in items %}{% set sum.net = sum.net + (item.qty * item.price) | round(2) %}{% endfor %}
{%- set tax = (sum.net * vat_rate / 100) | round(2) %}
```

Both templates work the totals out from the lines, in the order EN 16931 asks for: each line rounded to cents, then the sum, then the tax rounded once.

```text wrap
{%- macro money(amount) %}{{ "%.2f" | format(amount) }}{% endmacro %}
```

The XML writes every amount through this macro, as `1154.30`.

```text wrap
{% settings lang="de" currency="EUR" %}
```

The Word template prints the same amount for a German reader, as `1.154,30 €`, and dates as `20.11.2026`.

```text wrap
<ram:BilledQuantity unitCode="{{ item.unit }}">{{ item.qty }}</ram:BilledQuantity>
```

Each line carries a unit code from the UN/ECE list: `HUR` for an hour, `H87` for a piece and `C62` for one of anything.

## Make it yours

- The VAT number `DE000000000` and the addresses are placeholders. Put your own in the data.
- Some buyers take XRechnung in UBL syntax too. The [Peppol invoice](/docs/gallery/peppol-invoice/) shows a UBL template, and the engine fills either syntax the same way.
- The validator isn't available on rusticdoc Cloud. On your own service, [`validateXml=true`](/docs/use-cases/e-invoices/#check-against-en-16931) refuses an invoice that breaks a rule.
