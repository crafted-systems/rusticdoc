---
title: Template syntax
seoTitle: "Template syntax for Word, Excel, PowerPoint and PDF templates"
description: How to write tags, loops, conditions and expressions, what a missing value does, and how each format escapes values.
sidebar:
  order: 1
---

Office, text and PDF templates all share one syntax for values, conditions and loops, and [minijinja](https://docs.rs/minijinja) evaluates it.

## Fill your first template

`letter.txt` has two tags in it, and `letter.json` holds the data:

```text
Dear {{ customer.name }},
Total: {{ total | currency("KES") }}
```

Send both to `/v1/render`, and add `steps=convert` if you want a PDF:

```bash test
curl -F template=@letter.txt -F "data=<letter.json" \
  http://localhost:9027/v1/render -o filled.txt
grep -x 'Dear Ada,' filled.txt

curl -F template=@letter.txt -F "data=<letter.json" -F steps=convert \
  http://localhost:9027/v1/render -o letter.pdf
test "$(head -c 4 letter.pdf)" = "%PDF"
```

`-F "data=<letter.json"` sends the file's contents as a text field. Uploading it as a file with `-F data=@letter.json` does the same thing, whatever the file is called and wherever the part sits in the form. If a part isn't valid JSON, you get a `400`.

One thing about the form can still catch you out: the template is the first file part left once `data` and `ctx` are set aside, whatever its field name. A template sent with no data, or with `{}`, is still rendered, so a `data` part that went missing or was sent under another name gets a `422` naming the first tag with no value, not your template back.

## What a template can see

| Name | Comes from |
|---|---|
| Every key of `data` | The `data` field, which must be a JSON object. Anything else gets a `400` |
| `ctx` | The `ctx` field, also a JSON object. If `data` has a `ctx` key of its own, that one wins |
| `item`, `batch` | Added by [batch rendering](/docs/templates/batch/) |

## Tags

| Tag | What it does | Example |
|---|---|---|
| `{{ ... }}` | Prints an expression | `{{ customer.name }}` |
| `{% ... %}` | Runs a statement | `{% if vip %}` |
| `{# ... #}` | A comment, left out of the output | `{# checked by finance #}` |

Statements include `for`, `if`, `set`, `with`, `macro`, `call`, `filter`, and `include`, `import` and `extends`, which use [other templates](#use-other-templates). Office templates also have [`{% settings %}`](/docs/templates/translations/).

## Loops

`{% for %}` repeats whatever sits between it and `{% endfor %}`, and inside the loop `loop` gives you the position. An `if` on the `for` line filters the list, and `{% else %}` runs when the list is empty.

```bash test
cat > items.txt <<'EOF'
{% for i in items if i.qty -%}
  {{ loop.index }}/{{ loop.length }} {{ i.name }}
  {%- if not loop.last %}, {% endif %}
{%- else -%}
  Nothing
{%- endfor %}
EOF
cat > items.json <<'EOF'
{
  "items": [
    {"name": "Lamp", "qty": 2},
    {"name": "Plug", "qty": 0},
    {"name": "Desk", "qty": 1}
  ]
}
EOF
curl -F template=@items.txt -F data=@items.json \
  http://localhost:9027/v1/render -o out.txt
grep -x '1/2 Lamp, 2/2 Desk' out.txt
```

The names on `loop` include `index` (from 1), `index0` (from 0), `revindex`, `first`, `last`, `length`, `previtem`, `nextitem` and `depth`. `loop.cycle("odd", "even")` takes each value in turn, and `loop.changed(i.group)` is true when the value differs from the last item's, which suits a heading per group.

In a text template, `{% continue %}` skips to the next item and `{% break %}` leaves the loop:

```bash test
cat > first.txt <<'EOF'
{% for i in items %}{% if not i.qty %}{% continue %}{% endif %}{% if loop.index > 3 %}{% break %}{% endif %}{{ i.name }} {% endfor %}
EOF
curl -F template=@first.txt \
  -F 'data={"items":[{"name":"A","qty":1},{"name":"B","qty":0},{"name":"C","qty":2},{"name":"D","qty":1},{"name":"E","qty":1}]}' \
  http://localhost:9027/v1/render -o out.txt
test "$(cat out.txt)" = "A C "
```

Office templates refuse them: the rest of a loop's body holds the XML that closes its row, paragraph or slide. Skip items with `{% for i in items if i.qty %}` and stop early with `{% for i in items[:10] %}` instead.

A loop over an object, as in `{% for key, value in specs | items %}`, goes through the keys in the order the data has them. `dictsort` sorts them by key.

In an Office template, what repeats (text, a table row, paragraphs, sheet rows or slides) depends on where you put the opening and closing tags. See [Office formats](/docs/templates/office/).

## Use other templates

A header, an address block or a set of money macros can live in a template of its own, called a partial, and any number of templates can use it:

| Tag | What it does |
|---|---|
| `{% include "footer.txt" %}` | Prints the partial here, with the same values as the template |
| `{% include "notes.txt" ignore missing %}` | The same, and nothing when there's no such partial |
| `{% import "money.txt" as money %}` | Makes the partial's macros `money.eur(…)` and so on |
| `{% from "address.txt" import block %}` | Takes one macro by name |
| `{% extends "letter.html" %}` | Fills the `{% block %}`s of a base template. Text templates only |

A partial is a text template, such as a `.txt` or `.html` file, and a partial can use partials of its own, up to 8 deep. One render can use up to 64 partials holding 4 MB in all. The name has to be written as text, a string or a list of strings: `{% include name %}` only finds a partial sent with the request. Tags inside a `{# comment #}` or a `{% raw %}` block don't count, and a name that only appears under `ignore missing` may be missing.

Each name is looked up in this order:

1. A file part called `partials` sent with the request, by its file name. Send as many as you like: the ones no template names are dropped, unless a tag picks its partial from a variable.
2. A [stored template](/docs/guides/stored-templates/), by its alias, `alias@version` or id.

A part with the same name as a stored alias wins, and `/v1/templates/validate` warns that it stands in for the stored template.

In [rusticdoc Cloud](/docs/cloud/differences/), stored partials are found for a stored template rendered by `templateId`; a template sent as a file needs its partials sent with it.

On the command line, `rusticdoc render` and `rusticdoc validate` read each name as a path from the template's folder, so `{% include "parts/footer.txt" %}` reads `parts/footer.txt` beside it. A path that leaves the folder is refused.

```bash test
cat > money.txt <<'EOF'
{% macro eur(x) %}{{ x | currency("EUR") }}{% endmacro %}
EOF
cat > base.html <<'EOF'
<h1>{% block title %}Invoice{% endblock %}</h1>
<p>{% block body %}{% endblock %}</p>
EOF
cat > invoice.html <<'EOF'
{% extends "base.html" %}
{% import "money.txt" as money %}
{% block body %}Total {{ money.eur(total) }}{% endblock %}
EOF
curl -F template=@invoice.html -F partials=@base.html -F partials=@money.txt \
  -F 'data={"total":120}' http://localhost:9027/v1/render -o out.html
grep -x '<p>Total EUR 120.00</p>' out.html
```

A name that is neither sent nor stored gets a `422` naming it. To share a partial between many requests, store it once and point an alias at it:

```bash
curl -F template=@money.txt http://localhost:9027/v1/templates
curl -X PUT -H 'Content-Type: application/json' \
  -d '{"templateId":"<the id>"}' http://localhost:9027/v1/aliases/money
```

Then `{% import "money" as money %}` finds it in every template.

In an Office template, `include`, `import` and `from` work and `extends` doesn't. A partial's own text is escaped like a value, and each newline in it becomes a line break, so a macro can print a whole address block.

## Conditions

```text
{% if total > 1000 %}Large{% elif total > 0 %}Small{% else %}None{% endif %}
```

An empty list, an empty object, an empty string, `0`, `false` and `null` all count as false.

## Expressions

| Kind | How you write it |
|---|---|
| Lookups | `customer.name`, `items[0].name`, `items[1:]` |
| Literals | `"text"`, `12`, `1.5`, `true`, `[1, 2]`, `{"k": 1}` |
| Arithmetic | `+`, `-`, `*`, `/`, `//` (whole division), `%`, `**` |
| Joining text | `"INV-" ~ number` |
| Comparison | `==`, `!=`, `<`, `<=`, `>`, `>=` |
| Logic | `and`, `or`, `not`, `in`, `is` |
| Inline choice | `"yes" if vip else "no"` |
| Filters | `name \| upper`, `total \| currency("EUR")` |
| Assignment | `{% set net = qty * price %}` |

### A filter binds tighter than arithmetic

`a * b | currency("EUR")` applies the filter to `b` first and then multiplies a string by a number, which repeats the string. Put the arithmetic in brackets:

```bash test
cat > total.txt <<'EOF'
{{ a * b | currency("EUR") }}
{{ (a * b) | currency("EUR") }}
EOF
curl -F template=@total.txt -F 'data={"a":2,"b":3.5}' \
  http://localhost:9027/v1/render -o out.txt
test "$(cat out.txt)" = "$(printf 'EUR 3.50EUR 3.50\nEUR 7.00')"
```

Nothing flags the first line as a mistake, so check the totals the first time you render a template.

## Missing values are errors

An undefined value stops the render. A missing variable never prints as nothing, so a typo can't reach a customer as a blank.

Names are case-sensitive: `{{ Balance }}` doesn't find `balance` in the data. [Validating](/docs/templates/validate/) an Office template suggests the name you probably meant.

```bash test=fail
printf 'Hello {{ nobody }}\n' > missing.txt
curl -F template=@missing.txt -F 'data={"somebody":"Ada"}' \
  http://localhost:9027/v1/render
```

You get a `422`:

```json
{
  "error": "template_error",
  "message": "template error: undefined value (in <string>:1) (line 1)"
}
```

For an Office template, the message names the place instead of a line:

```text
template error: undefined value (word/document.xml paragraph 2: {{ nobody }})
```

All of these fail the same way when `a` is missing:

- `{% if a %}`, and `{% if a.b %}` when `a` has no `b`.
- `{% for i in a %}`.
- A filter that needs a value, like `{{ a | upper }}` or `{{ a | currency }}`.

There are three ways to let a value be absent:

```bash test
cat > optional.txt <<'EOF'
{{ nickname | default("friend") }}
{{ customer.phone | default("no phone") }}
{% if vip is defined %}VIP{% else %}Regular{% endif %}
EOF
curl -F template=@optional.txt -F 'data={"customer":{"name":"Ada"}}' \
  http://localhost:9027/v1/render -o out.txt
test "$(cat out.txt)" = "$(printf 'friend\nno phone\nRegular')"
```

`default` only covers one missing level, so `{{ customer.phone.area | default("x") }}` still fails when `customer.phone` is missing.

### Print every missing value as nothing

If your data is sparse by design, send `undefinedAsEmpty=true` to `/v1/render` or `/v1/render/batch`. For that request, every missing value prints as nothing, and so does every missing field of one. `date`, `currency`, `round` and `abs` print nothing for a missing value too, and a spreadsheet cell that holds only a missing value is left empty.

```bash test
printf 'Dear {{ customer.name }}{{ customer.title }}.' > sparse.txt
curl -F template=@sparse.txt -F 'data={"customer":{"name":"Ada"}}' \
  -F undefinedAsEmpty=true http://localhost:9027/v1/render -o out.txt
test "$(cat out.txt)" = "Dear Ada."
```

It hides typos as well, so only use it where you expect blanks, and run [validation](/docs/templates/validate/) without it.

### Null isn't missing

A key whose value is `null` is defined, so it doesn't raise an error and `default("x")` doesn't replace it. Use `default("x", true)` instead, which also replaces `""`, `0`, `false` and empty lists.

A `null` prints as nothing in an Office template and as `None` in a text template. `true` and `false` print as `True` and `False` in both.

## Escaping

Each format escapes values in its own way, so data can't add markup or keys of its own.

| Template | What happens to a value |
|---|---|
| DOCX, ODT, XLSX, ODS, PPTX, ODP | `&`, `<` and `>` are escaped for XML, and characters XML forbids are dropped. A value can't break the file |
| `.html`, `.htm`, `.xml`, `.svg` | `&`, `<`, `>`, `"`, `'` and `/` become character references, so a value is safe as text and in a quoted attribute |
| `.json` | A value is written as JSON, with its own quotes: `{{ name }}` gives `"Ada"`, and `{{ n }}` gives `5` |
| `.txt`, `.md`, `.csv` | Nothing is escaped |

`{{ value | safe }}` writes a value as it is in any of these, so keep it away from data you didn't write. In an Office template it skips the XML escaping and writes the value into the document's XML, so a value with a `<` in it produces a broken file. Keep it away from data there.

```bash test
printf '<p>{{ name }}</p><p>{{ name | safe }}</p>' > page.html
curl -F template=@page.html -F 'data={"name":"<b>&"}' \
  http://localhost:9027/v1/render -o page.out
test "$(cat page.out)" = '<p>&lt;b&gt;&amp;</p><p><b>&</p>'

printf '{"name":{{ name }},"count":{{ count }}}' > out-template.json
curl -F template=@out-template.json \
  -F 'data={"name":"say \"hi\"","count":5}' \
  http://localhost:9027/v1/render -o json.out
jq -e '.name == "say \"hi\"" and .count == 5' json.out
```

In a `.json` template, don't put quotes around a tag. `"{{ name }}"` would come out with two sets of quotes, so the service refuses any `.json` template that doesn't render to valid JSON:

```bash test
printf '{"name":"{{ name }}"}' > quoted.json
curl -F template=@quoted.json -F 'data={"name":"Ada"}' \
  http://localhost:9027/v1/render -o error.json || true
jq -e '.error == "template_error"
  and (.message | contains("remove any quotes"))' error.json
```

:::caution[Where escaping doesn't help]
Escaping makes a value safe as HTML or XML text. It doesn't make it safe inside a `<script>` or `<style>` block, in an unquoted attribute, or as a URL in `href` or `src`, where `javascript:` needs no special characters. Check values like these in your application first, and in a `<script>` block use `{{ value | tojson }}`.
:::

A newline in a value becomes a line break in DOCX and ODT, and stays a newline character in the other formats.

### Printing literal braces

To print `{{` in any template, write it as a string, `{{ "{{" }}`. A single `{` is fine on its own.

`{% raw %}...{% endraw %}` works in text templates. It isn't supported in Office templates, where it leaves stray `{#` and `#}` marks in the output.

### Whitespace

In a text template, a line that holds only a statement leaves its line break behind. Write `{%-` or `-%}` to remove the whitespace on that side. Office templates accept these marks and ignore them.

## Text formats

A file with one of these extensions is rendered whole, as UTF-8 text. Office files and [PDF templates](/docs/templates/pdf-templates/) have their own rules, and any other extension gets a `501`.

| Extension | Response without `steps` | With `steps=convert` |
|---|---|---|
| `.txt` | `text/plain` | PDF |
| `.md` | `text/markdown` | PDF |
| `.html`, `.htm` | `text/html` | PDF |
| `.csv` | `text/csv` | PDF |
| `.xml` | `application/xml` | PDF |
| `.json` | `application/json` | PDF |
| `.svg` | `image/svg+xml` | PDF |

:::caution[Text templates have no rich content]
Text templates have `currency`, `number`, `date`, `t`, `{% settings %}`, the [calculation helpers](/docs/templates/calculations/) and the built-in filters. The rich content filters only work in Office templates, and fail with a clear error in a text template. See [where each filter works](/docs/templates/filters/#where-each-filter-works).
:::

## Limits

| Limit | Value | If you go over |
|---|---|---|
| Evaluation steps in one render | 5,000,000 | `422`, `engine ran out of fuel` |
| Text template output | `RUSTICDOC_MAX_RENDER_BYTES`, default 64 MB | `400` |
| Office package once rendered | 256 MiB | `422` |

[Errors](/docs/reference/errors/) lists the error shapes, and [Validate a template](/docs/templates/validate/) shows how to find every problem in a template before you use it.
