---
title: Certificate template
seoTitle: "Certificate template for Word: a seal, signatures and a QR code to check it"
description: A landscape Word certificate template with an SVG seal from the data, a mark averaged from module scores, two signatories and a styled QR code to check it.
sidebar:
  order: 8
  label: Certificate
---

A course certificate on a landscape page with a double border. The seal is an SVG in the data, and it stays a vector drawing in the PDF. The overall mark and the wording that goes with it come from the module scores.

![A landscape course certificate with a gold border, a round seal, the recipient's name, two signature lines and a QR code with the seal in its middle](../../../../assets/gallery/certificate.png)

## Download

- [certificate.docx](/samples/gallery/certificate.docx), the Word template
- [certificate.json](/samples/gallery/certificate.json), the data that fills it
- [certificate.pdf](/samples/gallery/certificate.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/certificate.docx
curl -O https://rusticdoc.com/samples/gallery/certificate.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@certificate.docx -F "data=<certificate.json" \
  -F steps=convert -o certificate.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@certificate.docx -F "data=<certificate.json" \
  -F steps=convert http://localhost:9027/v1/render -o certificate.pdf
head -c 5 certificate.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{{ issuer.seal | image(width=58, alt=issuer.name ~ " seal") }}
```

Prints a [picture](/docs/templates/rich-content/#image) from a data URL in the JSON. PNG, JPEG, GIF, WebP and SVG all work, and a URL is never fetched.

```text wrap
{{ recipient.preferred_name or recipient.name }}
```

The [first value that is true](/docs/templates/conditions/#inline-conditions): the name the person goes by, when the record has one.

```text wrap
{{ course.length | duration("hours") | int }}
```

Reads an ISO 8601 [duration](/docs/templates/calculations/#durations), `PT48H`, as a number of hours.

```text wrap
{{ completed | date_diff(started, "weeks") }}
```

Whole [weeks between](/docs/templates/calculations/#dates) two dates.

```text wrap
{{ completed | date("%d") | int | words(ordinal=true) }}
```

The day of the month, [spelled out](/docs/templates/filters/#words) as certificates do: `twenty-third`.

```text wrap
{% set mark = course.modules | avg(attribute="score") | round | int %}
```

The [mean](/docs/templates/filters/#avg) of the modules' scores, as a whole number.

```text wrap
{% if mark >= 85 %}, with distinction{% elif mark >= 70 %}, with merit{% endif %}
```

Words that depend on the mark, inside a sentence.

```text wrap
{% for module in course.modules %}{{ module.name }}{{ "." if loop.last else " and " if loop.revindex == 2 else ", " }}{% endfor %}
```

A list [in one line](/docs/templates/office/#text-in-one-paragraph), with commas, an `and` before the last item and a full stop after it.

```text wrap
{{ course.modules | map(attribute="score") | min }}
```

The lowest score. `max` gives the highest.

```text wrap
{{ verify_url | barcode("qr", size=78, style="rounded", eye="rounded", color="#3A3222", logo=issuer.seal, alt="Check this certificate") }}
```

A QR code in the page's colours with [rounded modules](/docs/templates/rich-content/#qr-code-styles) and the seal [in its middle](/docs/templates/rich-content/#logos).

```text wrap
{{ signatories[0].name }}
{{ signatories[-1].name }}
```

The first and the last item of a list, [by position](/docs/templates/syntax/#expressions).

## Make it yours

- Swap `issuer.seal` for your own logo as a data URL. An SVG keeps its sharpness at any size.
- [Certificates in bulk](/docs/use-cases/certificates/) makes one for every person in a list with a single request, as a ZIP of PDFs or as one PDF with a page each.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
