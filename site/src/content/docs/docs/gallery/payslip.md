---
title: Payslip template
seoTitle: "Payslip template for Word: Kenyan statutory deductions and net pay"
description: A Word payslip template in Kenya shillings with earnings, PAYE, NSSF, SHIF and housing levy, net pay in figures and words, and a money macro in a partial.
sidebar:
  order: 6
  label: Payslip
---

A monthly payslip for an employee in Nairobi, with the statutory deductions a Kenyan payroll makes. Earnings and deductions sit in two tables side by side, and every amount is printed by one macro, kept in a partial that travels with the request.

![A payslip from a logistics company in Nairobi with earnings, statutory deductions, net pay in a shaded band and year-to-date figures](../../../../assets/gallery/payslip.png)

## Download

- [payslip.docx](/samples/gallery/payslip.docx), the Word template
- [payslip.json](/samples/gallery/payslip.json), the data that fills it
- [payslip.money.txt](/samples/gallery/payslip.money.txt), the partial that holds the macro
- [payslip.pdf](/samples/gallery/payslip.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files, the partial among them:

```bash
curl -O https://rusticdoc.com/samples/gallery/payslip.docx
curl -O https://rusticdoc.com/samples/gallery/payslip.json
curl -O https://rusticdoc.com/samples/gallery/payslip.money.txt
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@payslip.docx -F "data=<payslip.json" \
  -F partials=@payslip.money.txt \
  -F steps=convert -o payslip.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@payslip.docx -F "data=<payslip.json" \
  -F partials=@payslip.money.txt \
  -F steps=convert http://localhost:9027/v1/render -o payslip.pdf
head -c 5 payslip.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{% import "payslip.money.txt" as pay %}
```

Brings in the macros of a [partial](/docs/templates/syntax/#use-other-templates), a text template sent with the request in a `partials` part. The amounts are then `{{ pay.money(line.amount) }}`.

```text wrap
{% macro money(amount) %}{{ "−" if amount < 0 }}{{ amount | abs | number(2) }}{% endmacro %}
```

The partial itself. Change how amounts print here, and every payslip and every other template that imports it follows.

```text wrap
{{ period | start_of("month") | date("%d") }} to {{ period | end_of("month") | date("%d %B") }}
```

The first and last day of the pay period, from [any date in the month](/docs/templates/filters/#date-helpers).

```text wrap
{% set gross = earnings | sum(attribute="amount") %}
```

Gross pay: one attribute of a list, [added up](/docs/templates/calculations/#totals-averages-minimum-and-maximum) and kept under a name.

```text wrap
{{ pay.money(deductions | selectattr("statutory") | sum(attribute="amount")) }}
```

Totals only the lines [flagged](/docs/templates/calculations/#filtered-and-per-group-totals) statutory. `rejectattr` gives the rest.

```text wrap
{% if line.detail is defined %}, {{ line.detail }}{% endif %}
```

Prints a detail for the lines that [have one](/docs/templates/conditions/#tests).

```text wrap
{% for name, amount in employer_contributions | items %}
```

Walks an [object's names and values](/docs/templates/syntax/#loops), in the order the data has them.

```text wrap
{{ (net / gross * 100) | round(1) }}%
```

A share, [rounded](/docs/templates/calculations/#rounding) to one decimal.

```text wrap
{{ net | words(currency="DOLLAR") | replace("dollar", "shilling") | capitalize }}
```

Net pay [in words](/docs/templates/filters/#words).

```text wrap
{{ leave_balance_days | floor }}
```

The [whole days](/docs/templates/filters/#ceil-and-floor) in a balance of 12.5.

## Make it yours

- To make a payslip for every employee in one request, use [batch rendering](/docs/templates/batch/): put the employees in an array and name it in `splitBy`.
- On rusticdoc Cloud, a template sent as a file needs its partials sent with it, as here. A [stored template](/docs/guides/stored-templates/) finds stored partials by name.
- The figures are a sample, not tax advice: check the rates against the current KRA, NSSF and SHA rules before you use them.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
