---
title: Offer letter template
seoTitle: "Job offer letter template for Word: salary in words and contract clauses"
description: A Word job offer letter template in euros with the salary in figures and words, a paragraph that changes with the kind of contract, benefits from a list and a reply date.
sidebar:
  order: 9
  label: Offer letter
---

A letter offering a job, from a company in Dublin. Whole paragraphs come and go with the data: one for the kind of contract, one for relocation, and a sentence for the bonus.

![A one-page job offer letter with a letterhead, salary, a list of benefits, a signature and an acceptance block](../../../../assets/gallery/offer-letter.png)

## Download

- [offer-letter.docx](/samples/gallery/offer-letter.docx), the Word template
- [offer-letter.json](/samples/gallery/offer-letter.json), the data that fills it
- [offer-letter.pdf](/samples/gallery/offer-letter.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/offer-letter.docx
curl -O https://rusticdoc.com/samples/gallery/offer-letter.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@offer-letter.docx -F "data=<offer-letter.json" \
  -F steps=convert -o offer-letter.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@offer-letter.docx -F "data=<offer-letter.json" \
  -F steps=convert http://localhost:9027/v1/render -o offer-letter.pdf
head -c 5 offer-letter.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{{ candidate.name.split()[0] }}
```

The first name, as the first word of the full name. Text has the [methods](/docs/templates/filters/#methods) Python gives it.

```text wrap
{% if contract.kind == "permanent" %}…
{% elif contract.kind == "fixed_term" %}…
{% else %}…{% endif %}
```

Each branch starts in a [paragraph of its own](/docs/templates/office/#else-and-elif), and only the paragraphs for this kind of contract are kept.

```text wrap
{{ start_date | date_add(contract.months, "month") | date_sub(1) | date("%d %B %Y") }}
```

The last day of a fixed term: [months added](/docs/templates/calculations/#dates), then a day taken off.

```text wrap
{{ salary.amount | words(currency="EUR") }}
```

The salary [in words](/docs/templates/filters/#words), as contracts want it: `eighty-two thousand euros`.

```text wrap
{% set monthly = (salary.amount / 12) | round(2) %}
```

A [named value](/docs/templates/calculations/#store-values-with-set-and-namespace), worked out once and printed after.

```text wrap
{% if salary.bonus_percent %} You can also earn…{% endif %}
```

A sentence that is [kept or left out](/docs/templates/conditions/#blocks) inside its paragraph.

```text wrap
{% if not relocation %}{{ drop("paragraph") }}{% endif %}
```

The relocation paragraph [removes itself](/docs/templates/office/#paragraphs-and-rows) when there is nothing to offer.

```text wrap
{{ relocation | default(0, true) | currency }}
```

`relocation` is `null` in the sample. `default(0, true)` [stands in](/docs/templates/syntax/#null-isnt-missing) for it, so the tag has a number to print whether or not the paragraph stays.

```text wrap
{% for benefit in benefits %}•  …  {{ benefit }}{% endfor %}
```

A bullet per benefit, as [rows of a table](/docs/templates/office/#table-rows) with no borders.

```text wrap
{{ issued | date_add(reply_days) | date("%A %d %B %Y") }}
```

The reply date with its weekday: `Friday 20 November 2026`.

## Make it yours

- Set `contract.kind` to `permanent` or `casual` to see the other paragraphs.
- Set `relocation` to `2500` and the paragraph appears.
- [Contracts and letters](/docs/use-cases/contracts/) shows how to protect the PDF or prepare it for signing.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
