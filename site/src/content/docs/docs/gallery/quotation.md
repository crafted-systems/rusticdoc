---
title: Quotation template
seoTitle: "Quotation template for Word: sections, options, discount and VAT"
description: A Word quotation template in euros with lines grouped under section headings, an optional-items table, a discount, VAT and a link to accept online.
sidebar:
  order: 3
  label: Quotation
---

A quotation for services from a studio in Amsterdam, in euros. Lines sit under a heading for their section, optional items go to a table of their own, and the scope is HTML from a rich text field. The data holds no totals: the template works out the subtotal, discount and VAT.

![A quotation from a design studio in Amsterdam with lines under Design and Build headings, a discount, VAT, an options table and terms](../../../../assets/gallery/quotation.png)

## Download

- [quotation.docx](/samples/gallery/quotation.docx), the Word template
- [quotation.json](/samples/gallery/quotation.json), the data that fills it
- [quotation.pdf](/samples/gallery/quotation.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/quotation.docx
curl -O https://rusticdoc.com/samples/gallery/quotation.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@quotation.docx -F "data=<quotation.json" \
  -F steps=convert -o quotation.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@quotation.docx -F "data=<quotation.json" \
  -F steps=convert http://localhost:9027/v1/render -o quotation.pdf
head -c 5 quotation.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{% settings lang="en-ie" currency="EUR" %}
```

Sets the [language and currency](/docs/templates/translations/#settings-in-the-template) for the whole file, so `{{ item.price | currency }}` prints `€1,450.00` with no code in each tag.

```text wrap
{{ scope | html }}
```

Turns [HTML](/docs/templates/rich-content/#html) from the data into real paragraphs, bold text and a list, in the document's own font.

```text wrap
{% for item in items | rejectattr("optional") %}  …  {% endfor %}
```

The loop spans [two rows](/docs/templates/office/#table-rows), a section heading and the line under it, and leaves optional items out.

```text wrap
{% if not loop.changed(item.section) %}{{ drop("row") }}{% endif %}
```

[Removes](/docs/templates/office/#remove-an-element) the heading row unless this line starts a new section, so each heading prints once.

```text wrap
{{ item.unit if item.qty == 1 else item.unit ~ "s" }}
```

Chooses [between two values](/docs/templates/conditions/#inline-conditions): `day` for one, `days` for more.

```text wrap
{% for i in items if not i.optional %}{% set ns.net = ns.net + i.qty * i.price %}{% endfor %}
```

Adds up the lines that count, in a loop that [filters as it goes](/docs/templates/syntax/#loops) and prints nothing.

```text wrap
{% if discount_percent %}Discount {{ discount_percent }}%  …  {% endif %}
```

With the tags in the row's first and last cells, the [whole row goes](/docs/templates/conditions/#conditions-in-office-templates) when there's no discount.

```text wrap
{% if items | selectattr("optional") | list %}Options  …  {% endif %}
```

Opens in the heading above the options table and closes in the line below it, so the heading, the table and the line [go together](/docs/templates/office/#a-loop-around-a-table) when nothing is optional.

```text wrap
{{ issued | date_add(valid_days) | date("%d %B %Y") }}
```

The last day the quotation holds, [counted from](/docs/templates/calculations/#dates) the day it was issued.

```text wrap
{{ accept_url | link("accept it online") }}
```

A [link](/docs/templates/rich-content/#link) in running text.

## Make it yours

- Set `discount_percent` to `0` and the discount row disappears.
- Mark every item `"optional": false` and the options table goes with its heading.
- Sections print in the order the lines arrive, so sort the lines before you send them.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
