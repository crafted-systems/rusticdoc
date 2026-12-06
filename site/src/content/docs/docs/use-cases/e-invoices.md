---
title: Make e-invoices with Factur-X, ZUGFeRD and XRechnung
description: Fill EN 16931 invoice XML from JSON, and embed it in a PDF/A-3 to make a Factur-X or ZUGFeRD invoice that people and accounting software can both read.
sidebar:
  order: 2
---

An e-invoice carries its data as structured XML that the buyer's software reads, so nobody has to type it in again. EN 16931 is the European standard for that data. It has two syntaxes, CII and UBL. rusticdoc makes two kinds of e-invoice from it:

- **The XML on its own.** You fill an XML template from JSON. An XRechnung invoice in CII syntax is made this way.
- **A hybrid PDF.** The CII XML goes inside a PDF/A-3 invoice that people can read. Factur-X and ZUGFeRD 2 are the same format under two names.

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

- `factur-x` on a PDF that isn't PDF/A-3. Convert first, or put `convert` before `factur-x`.
- A `pdfa` level other than `PDF/A-3b` with `factur-x`.
- `convert`, `pdfa`, `pdfua` or `encrypt` after `factur-x`. A conversion would drop the XML, and PDF/A forbids encryption.

A `sign` step may follow `factur-x`. The signature is added after the invoice, which stays as it was.

## Check what you send

rusticdoc checks that the PDF can carry the invoice. It doesn't check the XML against the EN 16931 rules, so a missing VAT number or a total that doesn't add up still goes out. Check your template in CI, before it reaches a customer:

- Fill it with sample data from each case you have, such as a credit note, a zero-rated line or a discount.
- Run each XML through an EN 16931 validator, such as [Mustang](https://www.mustangproject.org/) or the validator of the network you send through. Mustang also checks the hybrid PDF.
- Run each PDF through [veraPDF](https://verapdf.org/) with `-f 3b`.

`rusticdoc validate` finds tags in the template that the data can't fill. See [validate a template](/docs/templates/validate/).

## Next

- [Generate invoices](/docs/use-cases/invoices/) covers the Word template, totals and batches.
- [Calculations](/docs/templates/calculations/) covers tax, rounding and due dates.
- [The pipeline](/docs/guides/pipeline/#steps) lists every step and its fields.
