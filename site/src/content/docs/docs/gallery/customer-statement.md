---
title: Customer statement template
seoTitle: "Customer statement template for Word: running balance and a SEPA payment QR code"
description: A Word statement of account template in euros with a running balance, open invoices aged from their dates, overdue amounts in red and a SEPA payment QR code.
sidebar:
  order: 7
  label: Customer statement
---

A monthly statement of account from a wholesaler in Cork, in euros. The data is a list of transactions and a list of open invoices. The template sorts them, keeps a running balance, works out how late each invoice is, and builds a QR code a banking app reads.

![A statement of account from a wholesaler in Cork with a running balance, two open invoices, one of them late, and a payment QR code](../../../../assets/gallery/customer-statement.png)

## Download

- [customer-statement.docx](/samples/gallery/customer-statement.docx), the Word template
- [customer-statement.json](/samples/gallery/customer-statement.json), the data that fills it
- [customer-statement.pdf](/samples/gallery/customer-statement.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/customer-statement.docx
curl -O https://rusticdoc.com/samples/gallery/customer-statement.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@customer-statement.docx -F "data=<customer-statement.json" \
  -F steps=convert -o customer-statement.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@customer-statement.docx -F "data=<customer-statement.json" \
  -F steps=convert http://localhost:9027/v1/render -o customer-statement.pdf
head -c 5 customer-statement.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{% for line in transactions | sort(attribute="date") %}
```

Prints the lines in [date order](/docs/templates/calculations/#sorting).

```text wrap
{{ line.date | date("%d %b %Y") if loop.first or line.date != loop.previtem.date else "" }}
```

Prints a date once for the lines that share it, by looking at [the item before](/docs/templates/calculations/#running-totals).

```text wrap
{{ "Invoice" if line.reference is startingwith("INV") else "Credit note" if line.reference is startingwith("CN") else "Payment" }}
```

Reads the kind of line from the start of its reference, with a [test](/docs/templates/conditions/#tests) and a chain of inline conditions.

```text wrap
{% set ns.balance = ns.balance + line.charge - line.payment %}{{ ns.balance | currency }}
```

A [running total](/docs/templates/calculations/#running-totals), kept in a namespace that starts at the opening balance.

```text wrap
{% set paid = transactions | selectattr("payment") | sort(attribute="date") | last %}
```

The most recent payment: the lines that have one, in date order, and the [last](/docs/templates/filters/#lists) of them.

```text wrap
{% set falls_due = item.date | date_add(terms_days) %}{% set days = statement_date | date_diff(falls_due) %}
```

When an invoice falls due, and how many [days late](/docs/templates/calculations/#dates) it is on the statement's date.

```text wrap
{% if days <= 0 %}…{% elif 0 < days <= 30 %}…{% else %}…{% endif %}
```

Comparisons [chain](/docs/templates/conditions/#combine-conditions), so `0 < days <= 30` reads as it does on paper.

```text wrap
{{ item.outstanding | currency | color("#b42318") }}
```

An overdue amount [in red](/docs/templates/rich-content/#color).

```text wrap
{{ dict(name=bank.name, iban=bank.iban, amount=due | round(2), text=customer.account_number) | qrdata("epc") | barcode("qr", size=82, alt="Pay this balance by bank transfer") }}
```

Builds the payment in the template, so the code always asks for the balance printed above. [`qrdata("epc")`](/docs/templates/filters/#payments) writes the SEPA credit transfer format and checks the IBAN.

```text wrap
{{ ("mailto:" ~ seller.email) | link }}
```

An email [link](/docs/templates/rich-content/#link) that shows the address.

```text wrap
{{ "Balance due" if due >= 0 else "In credit" }}
{{ due | abs | currency }}
```

The wording follows the sign, and [`abs`](/docs/templates/calculations/#rounding) drops it from the figure.

## Make it yours

- Move the statement date a month on and the first invoice turns from days late to more than 30 days late.
- The IBAN is the example one that banks publish for Ireland. Put your own in `bank.iban`: a wrong check digit is refused.
- Outside the euro area, [`qrdata`](/docs/templates/filters/#qrdata) also writes Swiss QR-bills and EMVCo codes such as Pix and PromptPay.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
