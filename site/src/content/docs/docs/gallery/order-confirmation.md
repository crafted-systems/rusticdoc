---
title: Order confirmation email template
seoTitle: "Order confirmation email template: HTML in, a ready .eml out"
description: "An order confirmation written as an HTML template. The result is an email, not a PDF: a MIME message with the subject set, the logo attached inside it and a plain-text part."
sidebar:
  order: 19
  label: Order confirmation email
---

An order confirmation from a tea company in Kericho, written as an HTML template. The result is an email file: a MIME message with an HTML part, the logo attached inside it and a plain-text part for clients that want one. rusticdoc makes the message and doesn't send it, so you hand the file to your mail server or provider.

![An order confirmation email with a logo, a thank-you line, three items with amounts, delivery, the total paid, a note on the M-PESA payment and a button to follow the order](../../../../assets/gallery/order-confirmation.png)

The picture is the same template printed to PDF on paper the size of the message. The result itself is the `.eml` file.

## Download

- [order-confirmation.html](/samples/gallery/order-confirmation.html), the template
- [order-confirmation-logo.png](/samples/gallery/order-confirmation-logo.png), the logo it shows
- [order-confirmation.json](/samples/gallery/order-confirmation.json), the data that fills it
- [order-confirmation.eml](/samples/gallery/order-confirmation.eml), the email rusticdoc makes of them. Open it in a mail client to see it

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/order-confirmation.html
curl -O https://rusticdoc.com/samples/gallery/order-confirmation-logo.png
curl -O https://rusticdoc.com/samples/gallery/order-confirmation.json
```

The logo goes in `assets`, and `to=eml` says what the `convert` step makes. On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@order-confirmation.html \
  -F "data=<order-confirmation.json" \
  -F assets=@order-confirmation-logo.png \
  -F steps=convert -F to=eml -o order-confirmation.eml
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@order-confirmation.html \
  -F "data=<order-confirmation.json" \
  -F assets=@order-confirmation-logo.png \
  -F steps=convert -F to=eml \
  http://localhost:9027/v1/render -o order-confirmation.eml
grep -E "^(Subject|X-Unsent|Content-ID)" order-confirmation.eml
```

The last line prints three headers of the message:

```text
Subject: Your order MT-20418 is confirmed
X-Unsent: 1
Content-ID: <1.order-confirmation-logo.png@rusticdoc>
```

With `to=html` in place of `to=eml` you get one HTML file with the logo inside it, and with neither you get a PDF.

## What's in the email

- The **subject** is the template's `<title>`, filled like the rest: `Your order {{ order.number }} is confirmed`.
- The **logo** is attached to the message and the page names it by `cid:`, so it shows without the reader's client fetching anything.
- The **plain-text part** is made from the page: paragraphs on their own lines, table cells apart by a tab, and the button's address in brackets after its words.
- There is no `From`, `To` or `Date`. Add them, or let your mail server do it. `X-Unsent: 1` makes Outlook open the file as a draft.

[What's in the email](/docs/guides/email/#whats-in-the-email) has the whole list.

## What the template uses

The page is laid out with tables and with styles written on each element, because some mail clients ignore a stylesheet. These tags are copied from it.

```text wrap
{%- settings lang="en-ke" currency="KES" -%}
```

Sets the language and the currency for the message. The dashes [trim the space](/docs/templates/syntax/#whitespace) around the tag.

```text wrap
{%- set goods = namespace(total=0) -%}
{%- for item in order.items %}{% set goods.total = goods.total + item.qty * item.price %}{% endfor -%}
{%- set total = goods.total + order.delivery_fee -%}
```

The data holds the items and the delivery fee. The template adds them up, with a [namespace](/docs/templates/calculations/#store-values-with-set-and-namespace) to carry the sum out of the loop.

```text wrap
{%- set first_name = customer.name.split(" ") | first -%}
```

Takes `Naliaka` from `Naliaka Wekesa` for the greeting.

```text wrap
{%- if order.delivery.method == "pickup" %}
and will have it ready at {{ order.delivery.point }} by {{ order.placed_at | date_add(1) | date("%A %d %B") }}.
{%- else %}
and will deliver it to {{ order.delivery.town }} by {{ order.placed_at | date_add(order.delivery.days) | date("%A %d %B") }}.
{%- endif %}
```

One sentence for an order to collect and another for one to deliver, each with a day worked out from when the order was placed by [`date_add`](/docs/templates/calculations/#dates).

```text wrap
{{ item.name }}{% if item.note is defined %}<br><span style="font-size:12px; color:#5f6b64;">{{ item.note }}</span>{% endif %}
```

A second line under an item's name when the item has a note, such as `Gift wrapped`.

```text wrap
{{ "Free" if order.delivery_fee == 0 else order.delivery_fee | number(2) }}
```

Prints the word in place of `0.00` when delivery costs nothing.

```text wrap
The total includes {{ (total - total / (1 + vat_percent / 100)) | round(2) | currency }} of VAT at {{ vat_percent }}%.
```

Prices include VAT, so the VAT is worked back out of the total and printed as `KES 579.31`.

```text wrap
<a href="{{ order.track_url }}" style="…">Follow your order</a>
```

A value in an attribute. The link is a styled `<a>`, which every mail client shows as a button.

## Make it yours

- Keep the layout in tables and the styles on each element, and keep images small. What a browser allows and what a mail client allows are different, so test the file in the clients your customers use.
- An image named by an `https://` address isn't attached. The reader's client fetches it, and many hide such images until the reader allows them.
- To send the message, add the addresses and pass the file to your provider's raw-message API or to an SMTP server. rusticdoc Cloud returns the file and sends nothing.
- A Word or Excel file can become an email too, through [`/v1/convert` with `to=eml`](/docs/guides/email/#a-document-as-an-email).
