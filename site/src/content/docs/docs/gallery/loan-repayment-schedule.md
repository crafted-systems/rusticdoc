---
title: Loan repayment schedule template
seoTitle: "Loan repayment schedule template for Word: amortisation table and chart"
description: A Word loan repayment schedule template in Kenya shillings with an amortisation table, shaded rows, totals, the instalment worked out from the rate and a chart.
sidebar:
  order: 12
  label: Loan repayment schedule
---

A repayment schedule for a twelve-month Sacco loan on a reducing balance. The rows come from your loan system. The template totals them, checks the instalment against the amount, rate and term, and draws a chart from the same rows.

![A loan repayment schedule from a Sacco in Nairobi with twelve instalments, totals and a column chart of principal and interest](../../../../assets/gallery/loan-repayment-schedule.png)

## Download

- [loan-repayment-schedule.docx](/samples/gallery/loan-repayment-schedule.docx), the Word template
- [loan-repayment-schedule.json](/samples/gallery/loan-repayment-schedule.json), the data that fills it
- [loan-repayment-schedule.pdf](/samples/gallery/loan-repayment-schedule.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/loan-repayment-schedule.docx
curl -O https://rusticdoc.com/samples/gallery/loan-repayment-schedule.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@loan-repayment-schedule.docx -F "data=<loan-repayment-schedule.json" \
  -F steps=convert -o loan-repayment-schedule.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@loan-repayment-schedule.docx -F "data=<loan-repayment-schedule.json" \
  -F steps=convert http://localhost:9027/v1/render -o loan-repayment-schedule.pdf
head -c 5 loan-repayment-schedule.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{% set rate = loan.rate_percent / 100 / 12 %}{% set growth = (1 + rate) ** months %}
```

The monthly rate, and one plus that rate [raised to the power](/docs/templates/calculations/#arithmetic) of the number of months.

```text wrap
{{ (loan.principal * rate * growth / (growth - 1)) | round(2) | currency(currency) }}
```

The instalment of a reducing-balance loan, worked out in the template: `KES 53,309.27`.

```text wrap
{% if months is divisibleby(12) %}, {{ months // 12 }} …{% elif months > 12 %}… {{ months % 12 }} months{% endif %}
```

Whole years with `//` and the months left over with `%`, behind a [test](/docs/templates/conditions/#tests).

```text wrap
{{ row.no | color(background=loop.cycle("#ffffff", "#f3f5f8"), scope="row") }}
```

Tints every second row: [`loop.cycle`](/docs/templates/syntax/#loops) takes the two fills in turn, and [`scope="row"`](/docs/templates/rich-content/#color) applies one to the row.

```text wrap
{{ schedule | sum(attribute="interest") | number(2) }}
```

The [total](/docs/templates/calculations/#totals-averages-minimum-and-maximum) of a column.

```text wrap
{{ (schedule | first).interest | number(2) }}
{{ (schedule | last).interest | number(2) }}
```

The first and last rows of a list.

```text wrap
{{ schedule | avg(attribute="interest") | round(2) | number(2) }}
```

The [mean](/docs/templates/filters/#avg) interest a month.

```text wrap
{{ schedule | chart(type="column", x="no", y=["principal", "interest"], width=470, height=120) }}
```

A native [chart](/docs/templates/rich-content/#chart) from the table's own rows. Its colours come from the Word file's theme, so change the theme and the chart follows.

```text wrap
{{ schedule[-1].due | date("%d %B %Y") }}
```

The date of the last instalment, [by position](/docs/templates/syntax/#expressions).

```text wrap
{{ loan.guarantors | join(" and ") }}
```

A short list as a phrase.

## Make it yours

- Send 24 or 36 rows and the term, the totals and the chart follow. Past one page, the table's header row repeats.
- The engine rounds each figure it prints. Keep the rounding of the schedule itself in your loan system, where the last instalment absorbs the difference.
- The chart is a real Word chart. In a DOCX it carries its values, though Word can't edit them.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
