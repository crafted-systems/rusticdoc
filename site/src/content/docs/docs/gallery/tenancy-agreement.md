---
title: Tenancy agreement template
seoTitle: "Tenancy agreement template for Word: clauses, an inventory and signatures"
description: A Word residential tenancy agreement template for Kenya with key terms, clauses, numbered special conditions, an inventory with a table per room and page numbers.
sidebar:
  order: 10
  label: Tenancy agreement
---

A three-page residential tenancy agreement for an apartment in Nairobi. The clauses are ordinary text with tags in them. The special conditions repeat as numbered paragraphs, and the inventory, on a page of its own, has a table for each room.

![The first page of a residential tenancy agreement: the parties, a table of key terms and numbered clauses](../../../../assets/gallery/tenancy-agreement.png)

## Download

- [tenancy-agreement.docx](/samples/gallery/tenancy-agreement.docx), the Word template
- [tenancy-agreement.json](/samples/gallery/tenancy-agreement.json), the data that fills it
- [tenancy-agreement.pdf](/samples/gallery/tenancy-agreement.pdf), the PDF rusticdoc makes of them

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/tenancy-agreement.docx
curl -O https://rusticdoc.com/samples/gallery/tenancy-agreement.json
```

On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@tenancy-agreement.docx -F "data=<tenancy-agreement.json" \
  -F steps=convert -o tenancy-agreement.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@tenancy-agreement.docx -F "data=<tenancy-agreement.json" \
  -F steps=convert http://localhost:9027/v1/render -o tenancy-agreement.pdf
head -c 5 tenancy-agreement.pdf
```

The last line prints `%PDF-`. Leave `steps=convert` out to get the filled Word file instead.

## What the template uses

These tags are copied from the template, each followed by what it does. An ellipsis stands for what sits between two tags.

```text wrap
{{ landlord.name | title }}
```

Names arrive in capitals, as an identity card prints them, and [`title`](/docs/templates/filters/#text) gives `Grace Achieng Odhiambo`.

```text wrap
{{ term.start | date_add(term.months, "month") | date_sub(1) | date("%d %B %Y") }}
```

The last day of the term, [worked out](/docs/templates/calculations/#dates) from its first day and its length.

```text wrap
{{ rent.amount | words(currency="DOLLAR") | replace("dollar", "shilling") }}
```

The rent [in words](/docs/templates/filters/#words).

```text wrap
{{ rent.due_day | words(ordinal=true) }}
```

`5` as `fifth`.

```text wrap
{{ (deposit // rent.amount) | words }}
```

How many months' rent the deposit is: [whole division](/docs/templates/calculations/#arithmetic), then words.

```text wrap
{{ utilities[:-1] | join(", ") }}{{ " and " if utilities | length > 1 else "" }}{{ utilities | last }}
```

A list with commas and a final `and`: all but the last item [joined](/docs/templates/filters/#lists), then the last.

```text wrap
{% if utilities and "water" not in utilities %} The rent covers water.{% endif %}
```

[Membership](/docs/templates/conditions/#membership) with `not in`, combined with `and`.

```text wrap
{% for condition in special_conditions %}10.{{ loop.index }}  {{ condition.title }}  …  {{ condition.text }}{% endfor %}
```

The loop opens in one paragraph and closes in the next, so [both repeat](/docs/templates/office/#paragraphs) for each condition, numbered by `loop.index`.

```text wrap
{% if special_conditions %}{{ drop("paragraph") }}{% endif %}There are none.
```

A line for an empty list, which [removes itself](/docs/templates/office/#paragraphs-and-rows) otherwise.

```text wrap
{{ "" | pagebreak }}Schedule: inventory
```

Starts the schedule on a [new page](/docs/templates/rich-content/#pagebreak).

```text wrap
{% for room in inventory | groupby("room") %}{{ room.grouper }} … table … {% endfor %}
```

The loop opens in the paragraph above a table and closes in the one below it, so each room gets [a heading, a table and a count](/docs/templates/office/#a-loop-around-a-table). Inside, a row loop walks `room.list`.

```text wrap
Tenancy agreement, {{ premises.unit }}, {{ premises.building }} · Initials: ________
```

The footer holds a tag beside Word's own page number fields, which print `Page 1 of 3` as they do in any document.

## Make it yours

- Send `"special_conditions": []` and clause 10 reads `There are none.`
- Rooms print in alphabetical order, because `groupby` sorts its groups.
- This is a sample layout, not legal advice. Have a lawyer check the clauses for your county and your kind of letting.

Open the template in Word or LibreOffice to change the layout: the tags are ordinary text. [The gallery](/docs/gallery/#find-a-template-by-what-it-uses) lists which template shows which part of the template language, and [validation](/docs/templates/validate/) checks your edited copy against your data.
