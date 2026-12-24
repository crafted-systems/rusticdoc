---
title: Delivery note template
seoTitle: "Delivery note template for Word, in German and English from one file"
description: A Word delivery note template that prints in German or English from one file, with translations in document properties, back orders in red and a column that drops out.
sidebar:
  order: 5
  label: Delivery note
---

A delivery note with no prices, from an office supplier in Hamburg. Every label is a translation key, and the German and English texts are custom document properties of the Word file. It prints in German as it is, and in English when the request says `lang=en`.

![A German delivery note, a Lieferschein, with five lines, two of them short and shaded red, a barcode and a tracking QR code](../../../../assets/gallery/delivery-note.png)

## Download

- [delivery-note.docx](/samples/gallery/delivery-note.docx), the Word template
- [delivery-note.json](/samples/gallery/delivery-note.json), the data that fills it
- [delivery-note.pdf](/samples/gallery/delivery-note.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/delivery-note.docx
curl -O https://rusticdoc.com/samples/gallery/delivery-note.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@delivery-note.docx -F "data=<delivery-note.json" \
  -F steps=convert -o delivery-note.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@delivery-note.docx -F "data=<delivery-note.json" \
  -F steps=convert http://localhost:9027/v1/render -o delivery-note.pdf
head -c 5 delivery-note.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

### In English

The same template and data, with one more field:

```bash test
curl -F template=@delivery-note.docx -F "data=<delivery-note.json" -F lang=en \
  -F steps=convert http://localhost:9027/v1/render -o delivery-note-en.pdf
head -c 5 delivery-note-en.pdf
```

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{{ "deliver_to" | t }}
```

Prints the label for a key with [`t`](/docs/templates/filters/#t), in the document's language.

```text wrap
lang = de
t.title = Delivery note
t.title.de = Lieferschein
```

These aren't tags but custom [document properties](/docs/templates/translations/#settings-in-document-properties), under File > Properties > Custom in Word. They hold the language and every text, so nothing about translation is typed on the page. A request's own `lang` wins.

```text wrap
{{ "parcels" | t(count=packages) }}
```

Picks the [plural form](/docs/templates/translations/#plurals-and-values-in-a-translation): `3 Pakete`, `1 Paket`.

```text wrap
{{ "weight" | t(kg=weight_kg | number(1)) }}
```

Fills `{kg}` in a translated text. [`number`](/docs/templates/filters/#number) writes `48,6` in German and `48.6` in English.

```text wrap
{{ dispatched | date("%A, %d %B %Y") }}
```

`%A` and `%B` print the day and the month [in the language](/docs/templates/filters/#language): `Dienstag, 17 November 2026`.

```text wrap
{{ (deliver_to.city | unaccent | upper)[:3] }}-{{ deliver_to.postcode }}
```

A sorting code in plain capitals: [`unaccent`](/docs/templates/filters/#unaccent) turns `München` into `Munchen`, and `[:3]` keeps three letters.

```text wrap
{% if items | selectattr("lot") | list | length == 0 %}{{ drop("column") }}{% endif %}
```

[Removes the lot column](/docs/templates/office/#columns) when no item has a lot number. The table is as wide as the text, so the other columns take up the room.

```text wrap
{{ (item.ordered - item.delivered) | color("#b42318", background="#fef3f2", scope="row") }}
```

Prints what is still to come in red, and [tints the whole row](/docs/templates/rich-content/#color).

```text wrap
{% for item in items if item.ordered > item.delivered %}…{% else %}…{% endfor %}
```

Lists the short lines in one sentence. The loop [filters](/docs/templates/syntax/#loops) the items, and its `else` covers a complete delivery.

```text wrap
{{ customer_reference | default("–", true) }}
```

Prints a dash for a reference that is missing, [`null` or empty](/docs/templates/syntax/#null-isnt-missing).

```text wrap
{% if notes is not empty %}{{ notes }}{% endif %}
```

[`is not empty`](/docs/templates/conditions/#empty) is false for a missing value, `null` and `""` alike.

## Make it yours

- Add a language by adding `t.<key>.fr` properties in Word, then send `lang=fr`.
- Set every `lot` to `null` and the column goes.
- Translations can also come with the request, in its `translations` field, or from the service's dictionaries. [Translations and settings](/docs/templates/translations/) explains the order.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
