---
title: School fee statement template
seoTitle: "School fee statement template for Word: fees, payments and an instalment plan"
description: A Word school fee statement template in Kenya shillings with the term's fees, payments received, the balance in colour, an instalment plan and M-PESA Paybill details.
sidebar:
  order: 11
  label: School fee statement
---

A fee statement for one pupil and one term, from a school in Mombasa. The template totals what was billed and what was paid, colours the balance, and splits it into instalments that fall on the last day of each month.

![A fee statement from a school in Mombasa with fees for the term, two payments, a balance due in red, three instalments and payment details](../../../../assets/gallery/school-fee-statement.png)

## Download

- [school-fee-statement.docx](/samples/gallery/school-fee-statement.docx), the Word template
- [school-fee-statement.json](/samples/gallery/school-fee-statement.json), the data that fills it
- [school-fee-statement.pdf](/samples/gallery/school-fee-statement.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/school-fee-statement.docx
curl -O https://rusticdoc.com/samples/gallery/school-fee-statement.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@school-fee-statement.docx -F "data=<school-fee-statement.json" \
  -F steps=convert -o school-fee-statement.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@school-fee-statement.docx -F "data=<school-fee-statement.json" \
  -F steps=convert http://localhost:9027/v1/render -o school-fee-statement.pdf
head -c 5 school-fee-statement.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{% set billed = charges | sum(attribute="amount") + balance_brought_forward %}
```

What was billed: the term's charges [added up](/docs/templates/calculations/#totals-averages-minimum-and-maximum), plus the balance from last term.

```text wrap
{% if balance_brought_forward %}Balance from last term  …  {% endif %}
```

A [table row](/docs/templates/conditions/#conditions-in-office-templates) that goes when nothing was carried over.

```text wrap
{% if not payments %}{{ drop("table") }}{% endif %}
```

With nothing paid yet, the [whole payments table goes](/docs/templates/office/#remove-an-element), and the line under it says so.

```text wrap
{{ payments | selectattr("method", "eq", "M-PESA") | list | length }}
```

[Counts](/docs/templates/calculations/#counts) the payments that came one way.

```text wrap
{{ (billed - received) | currency(currency) | color("#b42318" if billed > received else "#1a7f4b") }}
```

The balance in red while something is owed, and in green once it's cleared. The [colour](/docs/templates/rich-content/#color) is an expression like any other.

```text wrap
{% if billed > received %}Pay in instalments  …  {% endif %}
```

The heading, the plan's table and the line under it are [kept or removed together](/docs/templates/office/#a-loop-around-a-table).

```text wrap
{% set part = ((billed - received) / instalments / 100) | ceil * 100 %}
```

Each instalment, [rounded up](/docs/templates/filters/#ceil-and-floor) to a whole hundred.

```text wrap
{% for n in range(1, instalments + 1) %}Instalment {{ n }} of {{ loop.length }}
```

A row per number from [`range`](/docs/templates/filters/#functions), with no list in the data.

```text wrap
{{ statement.date | date_add(n - 1, "month") | end_of("month") | date("%A %d %B %Y") }}
```

The [last day](/docs/templates/filters/#date-helpers) of this month, of the next, and so on.

```text wrap
{{ (billed - received - part * (loop.length - 1) if loop.last else part) | number(2) }}
```

The last instalment takes what the rounding left.

```text wrap
{{ portal_url | barcode("qr", size=78, label="Parents portal", alt="Open the parents portal") }}
```

A QR code with a [line of text](/docs/templates/rich-content/#barcode) under it, as part of the picture.

## Make it yours

- Send `"payments": []` to see the statement before anything is paid.
- Set `instalments` to `2`, or to `4`.
- The Paybill number is made up. Use your own, and keep the admission number as the account so payments can be matched.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
