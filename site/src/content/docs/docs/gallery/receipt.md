---
title: Receipt template
seoTitle: "Receipt template for Word: M-PESA, card or cash, as a PDF"
description: A Word receipt template on A5 for a payment by M-PESA, card or cash, with VAT worked back from the total, the amount in words and a QR code.
sidebar:
  order: 2
  label: Receipt
---

A till receipt on A5 for a shop in Mombasa, paid by M-PESA. The data holds only the items and how they were paid for. The template adds them up, works the VAT back out of the total, and writes the amount in words.

![A receipt from a hardware shop in Mombasa with four items, VAT, a total paid by M-PESA and a QR code](../../../../assets/gallery/receipt.png)

## Download

- [receipt.docx](/samples/gallery/receipt.docx), the Word template
- [receipt.json](/samples/gallery/receipt.json), the data that fills it
- [receipt.pdf](/samples/gallery/receipt.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/receipt.docx
curl -O https://rusticdoc.com/samples/gallery/receipt.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@receipt.docx -F "data=<receipt.json" \
  -F steps=convert -o receipt.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@receipt.docx -F "data=<receipt.json" \
  -F steps=convert http://localhost:9027/v1/render -o receipt.pdf
head -c 5 receipt.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{{ "RCT-" ~ number | pad_left(6, "0") }}
```

Prints the number `8217` as `RCT-008217`: [`pad_left`](/docs/templates/filters/#pad_left-and-pad_right) fills it to six digits and `~` joins the text.

```text wrap
{% settings timezone="Africa/Nairobi" %}
```

The payment time is stored in UTC, and [`date`](/docs/templates/filters/#time-zones) prints it in Nairobi time. The tag shares a line with the date, so it leaves no empty paragraph.

```text wrap
{% set sum = namespace(total=0, pieces=0) %}
```

Starts the totals at nothing. A [namespace](/docs/templates/calculations/#store-values-with-set-and-namespace) is the way to carry a value out of a loop, and the row loop adds to it with `{% set sum.total = sum.total + item.qty * item.price %}`.

```text wrap
{% set net = (sum.total / (1 + vat_percent / 100)) | round(2) %}
```

Prices include VAT, so the net amount is the total divided back and [rounded](/docs/templates/calculations/#rounding) to cents.

```text wrap
{{ {"mpesa": "M-PESA", "card": "card", "cash": "cash"}[payment.method] | default("other means") }}
```

Turns a [code into a label](/docs/templates/conditions/#choose-between-several-cases), with a fallback for a code that isn't listed.

```text wrap
{% if payment.method == "mpesa" %}…{% elif payment.method == "card" %}…{% else %}…{% endif %}
```

Prints the line that fits the payment: the M-PESA transaction, the card's last four digits, or a thank-you for cash.

```text wrap
{{ sum.total | words(currency="DOLLAR") | replace("dollar", "shilling") | capitalize }}
```

Spells the amount out. [`words`](/docs/templates/filters/#words) has no words for KES, so it takes the generic dollar and `replace` renames it.

```text wrap
{{ customer.kra_pin | default("not given") }}
```

A [missing value](/docs/templates/syntax/#missing-values-are-errors) stops a render, and `default` lets this one be absent.

```text wrap
{{ item.name | truncate(38) }}
```

[Cuts](/docs/templates/filters/#truncate) a long item name so it stays on one line.

```text wrap
{{ verify_url | barcode("qr", size=74, alt="Check this receipt online") }}
```

A QR code with [alt text](/docs/templates/rich-content/#alt-text) for screen readers.

```text wrap
{# The total is added up as the rows print… #}
```

A [comment](/docs/templates/syntax/#tags) for whoever edits the template next. It's left out of the output.

## Make it yours

- Set `payment.method` to `card` and add `"last4": "4242"` to see the card line.
- Remove `customer.kra_pin`, or add one, and the line under the name follows.
- For a thermal printer, change the page size in Word. The table keeps its proportions.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
