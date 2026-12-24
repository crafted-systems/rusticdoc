---
title: Purchase order template
seoTitle: "Purchase order template for Word: VAT by rate, cost centres and a barcode"
description: A Word purchase order template in pounds with sorted lines, a cost centre looked up for each, VAT totalled by rate, approval limits and a Code 128 barcode.
sidebar:
  order: 4
  label: Purchase order
---

A purchase order from a bakery in Leeds, in pounds. Lines name their cost centre by an id, and the template looks the name up in a second list. VAT is totalled once per rate, and the approval wording depends on the order's size.

![A purchase order from a bakery in Leeds with five lines, VAT at two rates, an order total and a barcode of the order number](../../../../assets/gallery/purchase-order.png)

## Download

- [purchase-order.docx](/samples/gallery/purchase-order.docx), the Word template
- [purchase-order.json](/samples/gallery/purchase-order.json), the data that fills it
- [purchase-order.pdf](/samples/gallery/purchase-order.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/purchase-order.docx
curl -O https://rusticdoc.com/samples/gallery/purchase-order.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@purchase-order.docx -F "data=<purchase-order.json" \
  -F steps=convert -o purchase-order.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@purchase-order.docx -F "data=<purchase-order.json" \
  -F steps=convert http://localhost:9027/v1/render -o purchase-order.pdf
head -c 5 purchase-order.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{% for item in items | sort(attribute="sku") %}
```

Prints the lines in the [order of their codes](/docs/templates/calculations/#sorting), whatever order they arrive in.

```text wrap
{{ (cost_centres | selectattr("id", "eq", item.cost_centre) | first).name }}
```

[Looks up](/docs/templates/calculations/#lookups-and-joins-between-lists) the cost centre whose `id` the line carries, and prints its name.

```text wrap
{% for rate in items | groupby("vat") %}  …  {% endfor %}
```

One row per VAT rate. [`groupby`](/docs/templates/calculations/#filtered-and-per-group-totals) gives each group a `grouper`, the rate, and a `list`, its lines.

```text wrap
{% for i in rate.list %}{% set group.net = group.net + i.qty * i.price %}{% endfor %}
```

A [loop inside the row loop](/docs/templates/office/#else-and-elif) adds up one rate's lines.

```text wrap
{{ items | map(attribute="cost_centre") | unique | sort | join(", ") }}
```

Lists each cost centre once: [`map`](/docs/templates/filters/#lists-of-objects) takes one attribute, and `unique`, `sort` and `join` do the rest.

```text wrap
{% if total >= limits.director %}…{% elif total >= limits.manager %}…{% else %}…{% endif %}
```

The [first true branch](/docs/templates/conditions/#choose-between-several-cases) wins, so the limits are tested from the top.

```text wrap
{% if notes is defined and notes %}Notes  …  {% endif %}
```

The heading and the paragraph under it are [kept or removed together](/docs/templates/conditions/#conditions-in-office-templates). `is defined` lets the data leave `notes` out altogether.

```text wrap
{{ number | barcode("code128", width=150, height=30) }}
```

The order number as a [Code 128 barcode](/docs/templates/rich-content/#barcode) for the goods-in desk.

```text wrap
{{ buyer.name }} · Registered in England and Wales…
```

Tags work in the page footer too, and it repeats on every page.

## Make it yours

- Give a line `"vat": 5` and a third VAT row appears.
- Raise a price until the total passes `limits.director` and the approval line changes.
- `{% set all = namespace(net=0, vat=0) %}` sits in the table's header row, above the loops that add to it. A `set` inside a row loop belongs to that row.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
