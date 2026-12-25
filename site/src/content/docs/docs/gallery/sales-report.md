---
title: Sales report template in HTML
seoTitle: "HTML sales report template with its own CSS, images and fonts, as a PDF"
description: A monthly sales report written in HTML and CSS and laid out by Fagus. Its stylesheet, two SVG pictures and three font files go with the request as assets.
sidebar:
  order: 14
  label: Sales report (HTML)
---

A monthly sales report for a chain of markets in Kenya, written as an HTML template with a stylesheet of its own. Nothing it uses is on the service: the stylesheet, a logo, a background pattern and three font files all go with the request as [`assets`](/docs/guides/html/#assets). [Fagus](/docs/guides/html/), the service's HTML engine, lays it out on three A4 pages with a running title and page numbers.

![The first page of a sales report: a green cover band with a logo and the month, four figures in cards, a table of six branches with bars, and a summary box](../../../../assets/gallery/sales-report.png)

## Download

- [sales-report.html](/samples/gallery/sales-report.html), the template
- [sales-report.css](/samples/gallery/sales-report.css), its stylesheet
- [sales-report-logo.svg](/samples/gallery/sales-report-logo.svg) and [sales-report-leaves.svg](/samples/gallery/sales-report-leaves.svg), the logo and the pattern behind the cover
- [Arvo-Bold.ttf](/samples/gallery/Arvo-Bold.ttf), [AtkinsonHyperlegible-Regular.ttf](/samples/gallery/AtkinsonHyperlegible-Regular.ttf) and [AtkinsonHyperlegible-Bold.ttf](/samples/gallery/AtkinsonHyperlegible-Bold.ttf), the fonts
- [sales-report.json](/samples/gallery/sales-report.json), the data that fills it
- [sales-report.pdf](/samples/gallery/sales-report.pdf), the PDF rusticdoc makes of them

Arvo and Atkinson Hyperlegible are published under the [SIL Open Font License 1.1](https://openfontlicense.org/). The files are the ones in the [Google Fonts repository](https://github.com/google/fonts), unchanged, and the licence texts are beside them: [Arvo-OFL.txt](/samples/gallery/Arvo-OFL.txt) and [AtkinsonHyperlegible-OFL.txt](/samples/gallery/AtkinsonHyperlegible-OFL.txt).

## Render it

Fetch the files:

```bash
for file in sales-report.html sales-report.css sales-report-logo.svg \
    sales-report-leaves.svg Arvo-Bold.ttf AtkinsonHyperlegible-Regular.ttf \
    AtkinsonHyperlegible-Bold.ttf sales-report.json; do
  curl -O "https://rusticdoc.com/samples/gallery/$file"
done
```

The template goes in `template` and each file it uses in an `assets` part. On rusticdoc Cloud, with a [test key](/docs/start/quickstart/#make-a-test-key):

```bash
curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@sales-report.html -F "data=<sales-report.json" \
  -F assets=@sales-report.css \
  -F assets=@sales-report-logo.svg -F assets=@sales-report-leaves.svg \
  -F assets=@Arvo-Bold.ttf \
  -F assets=@AtkinsonHyperlegible-Regular.ttf \
  -F assets=@AtkinsonHyperlegible-Bold.ttf \
  -F steps=convert -o sales-report.pdf
```

On [your own container](/docs/start/quickstart/):

```bash test
curl -F template=@sales-report.html -F "data=<sales-report.json" \
  -F assets=@sales-report.css \
  -F assets=@sales-report-logo.svg -F assets=@sales-report-leaves.svg \
  -F assets=@Arvo-Bold.ttf \
  -F assets=@AtkinsonHyperlegible-Regular.ttf \
  -F assets=@AtkinsonHyperlegible-Bold.ttf \
  -F steps=convert http://localhost:9027/v1/render \
  -D headers.txt -o sales-report.pdf
grep -i -E "^x-(fonts-used|page-count)" headers.txt
```

The last line prints the two headers that show the assets were used:

```text
x-fonts-used: Arvo-Bold, AtkinsonHyperlegible-Bold, AtkinsonHyperlegible-Regular
x-page-count: 3
```

Leave `steps=convert` out to get the filled HTML page instead of a PDF.

## How the assets are found

```html
<link rel="stylesheet" href="sales-report.css">
<img src="sales-report-logo.svg" alt="{{ company.name }}" width="168" height="48">
```

The page names its stylesheet and its logo by file name, and the service matches each name to an asset of the request. Nothing is fetched from the network, so an address that starts with `https://` shows nothing.

```css
.cover {
  background: var(--leaf) url(sales-report-leaves.svg) right center / auto 100% no-repeat;
}
```

A stylesheet can name an asset too. The pattern behind the cover is the second SVG file.

```css
html { font: 10pt/1.45 "Atkinson Hyperlegible", sans-serif; }
h1, h2, h3, .value { font-family: "Arvo", serif; font-weight: 700; }
```

A font is found by its family name, not its file name, so there is no `@font-face` rule to write. Send a file for each weight the page uses: the bold text here is drawn from `AtkinsonHyperlegible-Bold.ttf`.

## What the layout uses

```css
@page {
  size: A4;
  margin: 22mm 18mm 20mm;
  @top-left { content: string(report); }
  @bottom-right { content: "Page " counter(page) " of " counter(pages); }
}
h1 { string-set: report content(); }
```

The paper, the margins and what is printed in them are [CSS for paged media](/docs/guides/html/#page-layout). The month in the page's `h1` is kept as a running string and printed at the top of every page after the first, and the page number at the bottom.

```css
.figures { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4mm; }
.new-page { break-before: page; }
tr { break-inside: avoid; }
```

The four figures are a CSS grid and the cover is a flex box. The product list starts on a new page, no row is split between two pages, and the table's `<thead>` repeats at the top of each page it runs onto.

## What the template uses

An HTML template is a [text template](/docs/templates/syntax/#text-formats), so tags go anywhere in the file and a loop repeats the lines between its tags.

```text wrap
{%- settings lang="en-ke" currency="KES" -%}
```

Sets the language and the currency for the whole page. The dashes [trim the space](/docs/templates/syntax/#whitespace) around the tag, so it leaves no empty line in the HTML.

```text wrap
{%- macro change(now, before) -%}
  {%- set percent = ((now - before) / before * 100) | round(1) -%}
  <span class="{{ 'up' if percent >= 0 else 'down' }}">{{ "+" if percent >= 0 }}{{ percent | number(1) }}%</span>
{%- endmacro -%}
```

A macro written once and called for every branch and for the total: `{{ change(branch.revenue, branch.previous) }}`. It prints the change on last month with its sign, in a `span` whose class colours it green or red.

```text wrap
<span class="bar" style="width: {{ (branch.revenue / best * 100) | round(1) }}%"></span>
```

Each bar is a `span` whose width is the branch's revenue as a share of the best branch's. A value can go in an attribute as well as in text, which is how the chart is drawn with no picture.

```text wrap
{%- if branch.revenue >= branch.previous %}{% continue %}{% endif -%}
{%- if fell.count == 3 %}{% break %}{% endif -%}
```

The summary names the branches that fell, and stops at three. [`{% continue %}` and `{% break %}`](/docs/templates/syntax/#loops) work in text templates, and the count is kept in a [namespace](/docs/templates/calculations/#store-values-with-set-and-namespace).

```text wrap
{%- for product in products | selectattr("revenue", "gt", floor) | sort(attribute="revenue", reverse=true) %}
```

The data holds 33 products in no order. The loop keeps the ones above the floor the data sets and [sorts](/docs/templates/calculations/#sorting) them by revenue, largest first.

```text wrap
<tr{% if loop.index <= 3 %} class="top"{% endif %}>
```

The first three rows get a class, and the stylesheet shades them.

```text wrap
<span class="tag {{ product.category | lower | replace(' ', '-') }}">{{ product.category }}</span>
```

Turns `Fresh produce` into the class `fresh-produce`, so each category has a colour in the stylesheet and the data needs no colour codes.

## Make it yours

- Fagus runs no JavaScript and fetches nothing, so draw charts in HTML and CSS as the bars are here, or as an inline SVG the template fills.
- A logo or a font that every report uses can be [uploaded or mounted once](/docs/guides/assets/) and left out of the request. A page names a stored asset the same way.
- The rich content filters, such as `barcode`, `image` and `chart`, are for Office templates. In HTML, write the `<img>` or the SVG yourself.
- For PDF/A or a tagged PDF from the same page, see [PDF/UA and PDF/A](/docs/guides/html/#pdfua-and-pdfa).
