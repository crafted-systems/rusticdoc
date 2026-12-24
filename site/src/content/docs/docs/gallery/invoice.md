---
title: Invoice template
seoTitle: "Invoice template for Word: line items, a total and a payment QR code"
description: A Word invoice template with a row per line item, a total and a payment QR code, the JSON that fills it and the PDF rusticdoc makes of it.
sidebar:
  order: 1
  label: Invoice
---

This is the invoice the rest of the documentation uses, in Kenya shillings. It's the place to start: one table row repeats for each line item, and everything else is a value printed where its tag sits.

![An invoice from Mawingu Coffee Co. with four line items, a total in Kenya shillings and a QR code](../../../../assets/gallery/invoice.png)

## Download

- [invoice-template.docx](/samples/invoice-template.docx), the Word template
- [invoice.json](/samples/invoice.json), the data that fills it
- [invoice.pdf](/samples/invoice.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files:

```bash
curl -o invoice.docx https://rusticdoc.com/samples/invoice-template.docx
curl -O https://rusticdoc.com/samples/invoice.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@invoice.docx -F "data=<invoice.json" \
  -F steps=convert -o invoice.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@invoice.docx -F "data=<invoice.json" \
  -F steps=convert http://localhost:9027/v1/render -o invoice.pdf
head -c 5 invoice.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{% for item in items %}{{ item.name }}  …  {% endfor %}
```

Repeats the [table row](/docs/templates/office/#table-rows) once per item. The opening tag is in the row's first cell and the closing tag in its last.

```text wrap
{{ item.price | currency(currency) }}
```

Prints money with [`currency`](/docs/templates/filters/#currency). The code comes from the data, so one template serves every currency you bill in.

```text wrap
{{ (item.qty * item.price) | currency(currency) }}
```

Multiplies before it formats. The brackets matter, because a [filter binds tighter](/docs/templates/syntax/#a-filter-binds-tighter-than-arithmetic) than `*`.

```text wrap
{{ issued | date("%d %B %Y") }}
```

Prints an ISO date as `06 November 2026` with [`date`](/docs/templates/filters/#date).

```text wrap
{{ payment_url | barcode("qr", size=68) }}
```

Draws a [QR code](/docs/templates/rich-content/#barcode) 68 points wide from a link in the data.

## Make it yours

- [Generate invoices](/docs/use-cases/invoices/) goes further with this template: totals worked out in the template, PDF/A, and an e-invoice attached as Factur-X.
- The other templates in the gallery are set in Liberation Sans, which the engine has. This one is set in Calibri and Cambria, which it replaces with Carlito and Caladea, fonts of the same widths.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
