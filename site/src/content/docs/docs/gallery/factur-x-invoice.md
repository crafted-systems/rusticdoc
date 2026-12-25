---
title: Factur-X and ZUGFeRD invoice template
seoTitle: "Factur-X and ZUGFeRD invoice template: a PDF/A-3 with its XML inside"
description: A French invoice as a Word template and a CII XML template, filled from one JSON file. One request makes a PDF/A-3b with factur-x.xml inside, in the EN 16931 profile.
sidebar:
  order: 15
  label: Factur-X and ZUGFeRD invoice
---

A French invoice that is two things in one file: a PDF a person reads, and XML inside it that accounting software reads. That is a Factur-X invoice. ZUGFeRD, from version 2.1 on, is the same format under its German name, so a buyer who asks for either one takes this file.

Two templates are filled from the same data: a Word template for the page, and an XML template for the invoice in CII syntax. The [`factur-x` step](/docs/use-cases/e-invoices/#embed-it-in-the-pdf) converts the page to PDF/A-3b and puts the XML in it.

![A French invoice from a lighting workshop in Lyon to a bookshop in Bordeaux, with four lines, VAT at 20% and a note that its data is attached as factur-x.xml](../../../../assets/gallery/factur-x-invoice.png)

## Download

| File | What it is |
|---|---|
| [factur-x-invoice.docx](/samples/gallery/factur-x-invoice.docx) | The Word template of the page |
| [factur-x-invoice.xml](/samples/gallery/factur-x-invoice.xml) | The XML template, in CII syntax |
| [factur-x-invoice.json](/samples/gallery/factur-x-invoice.json) | The data that fills both |
| [factur-x-invoice.pdf](/samples/gallery/factur-x-invoice.pdf) | The result: a PDF/A-3b with `factur-x.xml` inside, in the Factur-X profile **EN 16931** (guideline `urn:cen.eu:en16931:2017`), which ZUGFeRD also calls Comfort |

The result was made by rusticdoc 0.10.3 and checked two ways, as the repository's own tests check e-invoices. The [Mustang validator](/docs/use-cases/e-invoices/#check-against-en-16931) passes the XML inside it against the EN 16931 rules and the French rules it knows, and [veraPDF](https://verapdf.org/) passes the file as PDF/A-3b.

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/factur-x-invoice.docx
curl -O https://rusticdoc.com/samples/gallery/factur-x-invoice.xml
curl -O https://rusticdoc.com/samples/gallery/factur-x-invoice.json
```

The XML template goes in `facturxTemplate`, and `factur-x` follows `convert` in `steps`. On rusticdoc Cloud:

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@factur-x-invoice.docx \
  -F facturxTemplate=@factur-x-invoice.xml \
  -F "data=<factur-x-invoice.json" \
  -F steps=convert,factur-x -o factur-x-invoice.pdf
```

A [test key](/docs/start/quickstart/#make-a-test-key) marks the page of every PDF it makes, so send an invoice a buyer will receive with a live key.

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@factur-x-invoice.docx \
  -F facturxTemplate=@factur-x-invoice.xml \
  -F "data=<factur-x-invoice.json" -F steps=convert,factur-x \
  http://localhost:9027/v1/render -o factur-x-invoice.pdf
grep -aqE 'pdfaid:part(>|=")3' factur-x-invoice.pdf
grep -ao 'fx:ConformanceLevel[^/]*' factur-x-invoice.pdf | head -1
```

The first `grep` finds the PDF/A-3 mark in the file's metadata, and the second prints the profile written beside it: `fx:ConformanceLevel>EN 16931<`.

The profile is `EN16931` unless the request says otherwise. For another, set `facturxConformanceLevel` and change the guideline ID in the XML to match, as [Profiles](/docs/use-cases/e-invoices/#profiles) lists them.

To see the XML by itself, send the XML template as `template` with no steps:

```bash test
curl -F template=@factur-x-invoice.xml -F "data=<factur-x-invoice.json" \
  http://localhost:9027/v1/render -o invoice.xml
grep -o '<ram:GrandTotalAmount>1842.00</ram:GrandTotalAmount>' invoice.xml
```

## What the XML template uses

An XML template is a [text template](/docs/templates/syntax/#text-formats): tags go anywhere in the file, and every value is escaped for XML. These lines are copied from it.

```text wrap
{%- set sum = namespace(net=0) %}
{%- for item in items %}{% set sum.net = sum.net + (item.qty * item.price) | round(2) %}{% endfor %}
{%- set tax = (sum.net * vat_rate / 100) | round(2) %}
```

The data holds quantities and prices, and no totals. Each line is rounded to cents, the lines are added and the tax is rounded once, which is the order EN 16931 asks for. The Word template does the same sums, so the page and the XML can't disagree.

```text wrap
{%- macro money(amount) %}{{ "%.2f" | format(amount) }}{% endmacro %}
```

A macro that writes an amount with two decimals and a point, whatever the language of the page: `<ram:GrandTotalAmount>{{ money(sum.net + tax) }}</ram:GrandTotalAmount>`.

```text wrap
{%- macro day(value) %}<udt:DateTimeString format="102">{{ value | date("%Y%m%d") }}</udt:DateTimeString>{% endmacro %}
```

CII writes a date as `20261118` inside an element that names the format. The macro keeps that in one place for the four dates of the invoice.

```text wrap
{%- for code, text in mentions | items %}
    <ram:IncludedNote>
      <ram:Content>{{ text }}</ram:Content>
      <ram:SubjectCode>{{ code }}</ram:SubjectCode>
    </ram:IncludedNote>
{%- endfor %}
```

French law asks every invoice between businesses for three statements: the fixed recovery fee (`PMT`), the late payment penalty (`PMD`) and the discount for early payment (`AAB`). The data holds them under their codes, and [`| items`](/docs/templates/syntax/#loops) loops over the codes and the texts together.

```text wrap
{%- if customer.vat_id is defined %}
```

The buyer's VAT number is written when the data has one, and its whole element is left out when it doesn't.

## What the Word template uses

```text wrap
{% settings lang="fr" currency="EUR" %}
```

Numbers, money and dates on the page follow French rules: `1 842,00 €`. The XML keeps its own plain formats.

```text wrap
{% for code, text in mentions | items %}{{ text }} {% endfor %}
```

Prints the same three statements at the foot of the page, as one paragraph.

```text wrap
{% if customer.vat_id is defined %}TVA {{ customer.vat_id }}{% else %}{{ drop("paragraph") }}{% endif %}
```

Prints the buyer's VAT number, or [removes the paragraph](/docs/templates/office/#remove-an-element) when there is none.

## Make it yours

- The identifiers in the sample are placeholders, such as the SIREN `000000000`. Put your own in the data, and add the fields your buyers ask for to the XML template.
- Check your own invoices before a buyer does. With a [validator beside the service](/docs/use-cases/e-invoices/#check-against-en-16931), `validateXml=true` refuses an invoice that breaks a rule, with the report.
- The validator isn't available on rusticdoc Cloud. Check a template's XML with a validator of your own before you rely on it there.
- For a German public buyer, see the [XRechnung invoice](/docs/gallery/xrechnung-invoice/). For an invoice sent over Peppol, see the [Peppol invoice](/docs/gallery/peppol-invoice/).
