---
title: Peppol invoice template
seoTitle: "Peppol invoice template: UBL XML with the PDF inside"
description: A Belgian invoice as a UBL template and a Word template, filled from one JSON file. One request returns a Peppol BIS Billing 3.0 invoice in UBL, with the PDF attached inside the XML.
sidebar:
  order: 17
  label: Peppol invoice
---

An invoice from a printer in Ghent to a café in Antwerp, to send over the Peppol network. A Peppol invoice is UBL XML, and the result of this request is an XML file, not a PDF. The page a person reads travels inside it as an attachment.

Two templates are filled from the same data: a UBL template for the invoice and a Word template for the page. The [`ubl` step](/docs/use-cases/e-invoices/#peppol-and-ubl) converts the page to PDF and puts it in the XML.

![A Dutch-language invoice from a printer in Ghent to a café in Antwerp, with four lines, VAT at 21% and a note that the invoice was sent over Peppol as a UBL file](../../../../assets/gallery/peppol-invoice.png)

## Download

| File | What it is |
|---|---|
| [peppol-invoice.xml](/samples/gallery/peppol-invoice.xml) | The XML template, in UBL 2.1 syntax |
| [peppol-invoice.docx](/samples/gallery/peppol-invoice.docx) | The Word template of the page |
| [peppol-invoice.json](/samples/gallery/peppol-invoice.json) | The data that fills both |
| [peppol-invoice.filled.xml](/samples/gallery/peppol-invoice.filled.xml) | The result: a UBL invoice written to **Peppol BIS Billing 3.0** (customization `urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:2017:poacc:billing:3.0`), with the PDF inside |
| [peppol-invoice.pdf](/samples/gallery/peppol-invoice.pdf) | The page by itself, for a look at what the XML carries |

The result was made by rusticdoc 0.10.3. The [Mustang validator](/docs/use-cases/e-invoices/#check-against-en-16931) the repository's tests use passes it against the EN 16931 rules for UBL. The Peppol rules go further, on the format of the identifiers for one, and they were not run: the repository has no tool for them, and your access point checks them when it takes the invoice.

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/peppol-invoice.xml
curl -O https://rusticdoc.com/samples/gallery/peppol-invoice.docx
curl -O https://rusticdoc.com/samples/gallery/peppol-invoice.json
```

The UBL template goes in `ublTemplate`, and `ubl` follows `convert` in `steps`. On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@peppol-invoice.docx -F ublTemplate=@peppol-invoice.xml \
  -F "data=<peppol-invoice.json" -F steps=convert,ubl \
  http://localhost:9027/v1/render -D headers.txt -o F-2026-0907.xml
grep -i "^content-type" headers.txt
grep -o '<cbc:PayableAmount currencyID="EUR">1276.55</cbc:PayableAmount>' F-2026-0907.xml
grep -o 'mimeCode="application/pdf"' F-2026-0907.xml
```

The answer is `application/xml`. The last line finds the PDF, which sits in the XML as base64 under the invoice's number. With the line broken up for reading, it looks like this:

```xml
<cac:AdditionalDocumentReference>
  <cbc:ID>F-2026-0907</cbc:ID>
  <cac:Attachment>
    <cbc:EmbeddedDocumentBinaryObject mimeCode="application/pdf" filename="peppol-invoice.pdf">JVBERi0xLjcK…
```

The PDF takes the name of the Word template, so name the template as the attachment should be called.

On rusticdoc Cloud the `ubl` step needs a live key, because a [test key refuses it](/docs/cloud/differences/#what-the-cloud-refuses-or-limits):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_LIVE_KEY" \
  -F template=@peppol-invoice.docx -F ublTemplate=@peppol-invoice.xml \
  -F "data=<peppol-invoice.json" -F steps=convert,ubl \
  -o F-2026-0907.xml
```

rusticdoc makes the file. Your access point sends it on the Peppol network.

## What the XML template uses

```text wrap
{%- macro party(who) %}
      <cbc:EndpointID schemeID="{{ who.peppol.scheme }}">{{ who.peppol.id }}</cbc:EndpointID>
      <cac:PartyName>
        <cbc:Name>{{ who.name }}</cbc:Name>
      </cac:PartyName>
      …
{%- endmacro %}
```

The seller and the buyer are written by one macro, called as `{{ party(seller) }}` and `{{ party(customer) }}`, so the two can't drift apart. Each party has a Peppol ID: scheme `0208` is a Belgian enterprise number. The two in the sample are invented.

```text wrap
{%- if who.contact is defined %}
      <cac:Contact>
        <cbc:Name>{{ who.contact.name }}</cbc:Name>
        …
{%- endif %}
```

Inside the macro, a contact is written for the party that has one in the data, which is the seller.

```text wrap
<cbc:IssueDate>{{ issued }}</cbc:IssueDate>
```

UBL writes a date as `2026-11-24`, which is how the data holds it, so it needs no filter.

```text wrap
{%- macro money(amount) %}{{ "%.2f" | format(amount) }}{% endmacro %}
```

Every amount goes through this macro: `<cbc:PayableAmount currencyID="{{ currency }}">{{ money(sum.net + tax) }}</cbc:PayableAmount>`.

```text wrap
<cbc:BuyerReference>{{ buyer_reference }}</cbc:BuyerReference>
<cac:OrderReference>
  <cbc:ID>{{ order_reference }}</cbc:ID>
</cac:OrderReference>
```

Peppol asks for a buyer reference or an order number. The sample has both.

## What the Word template uses

```text wrap
{% settings lang="nl-be" currency="EUR" %}
```

The page is in Dutch as written in Belgium: `€ 1.276,55`, and dates as `24/11/2026`.

```text wrap
{% for item in items %}{{ item.name }} … {{ (item.qty * item.price) | round(2) | number(2) }}{% endfor %}
```

One [table row](/docs/templates/office/#table-rows) for each line, with the amount worked out and rounded as the XML does it.

## Make it yours

- Put your own enterprise numbers and VAT numbers in the data. The scheme of a Peppol ID depends on the country: `0208` in Belgium, `0106` or `0190` in the Netherlands, `9930` for a German VAT number.
- A credit note is the same request with a `CreditNote` template in `ublTemplate`.
- Only [`sign`](/docs/use-cases/e-invoices/#sign-the-invoice) may follow `ubl` in `steps`, because the result is XML.
- For a PDF with the XML inside it, the other way round, see the [Factur-X and ZUGFeRD invoice](/docs/gallery/factur-x-invoice/).
