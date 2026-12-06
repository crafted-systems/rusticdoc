# HTML to PDF

<!-- Generated from site/src/content/docs/docs/guides/html.md by site/scripts/generate-skills.mjs. Do not edit. -->

Turn HTML and CSS you write for print into PDF with Fagus, a layout engine with no browser and no network access.

HTML goes to [Fagus](https://fagus.niklasforst.de/docs), a layout engine written in Rust that prints HTML and CSS the way Chrome does and writes the PDF itself. It needs no browser, runs no JavaScript and fetches nothing, so the images, stylesheets and fonts a page uses travel with the request, or are [assets the service holds](assets.md).

```bash
curl -F files=@invoice.html -F assets=@invoice.css -F assets=@logo.png \
  http://localhost:9027/v1/convert -o invoice.pdf
head -c4 invoice.pdf | grep -q %PDF
```

`.html`, `.htm` and `.xhtml` files go to Fagus whenever the output is PDF, both on `/v1/convert` and in a `convert` step on [`/v1/render`](https://rusticdoc.com/docs/guides/pipeline/). With `to=html` or `to=eml` the page comes back as one HTML file or an email, with its assets inside, as [HTML and email](email.md) describes. Every other format still goes to LibreOffice.

## What it is for

Fagus suits HTML written to be printed: invoices, statements, reports and letters you control. It doesn't suit live web pages.

| Works | Doesn't work |
|---|---|
| Flexbox, grid and multi-column layout, all breaking across pages | JavaScript, which never runs |
| Tables whose `<thead>` and `<tfoot>` repeat on every page | Fetching a URL. There's no route that renders one |
| `@page` size and margins, named pages, `:first`, `:left` and `:right` pages | `<link href>` and `url()` that name a file anywhere else, and `@import`. Send the file as an asset, or give it to the service |
| Headers and footers in all 16 margin boxes, page counters, running strings and running elements | `:hover`, transitions and animations. A page prints as it first appears |
| Footnotes with `float: footnote`, and a table of contents with `target-counter()` and dot leaders | |
| `break-before`, `break-after`, `break-inside`, orphans, widows, and `break-before: right` for chapters | |
| Hyphenation with `hyphens: auto` and a `lang` | |
| PNG, JPEG, GIF, SVG and WebP images, as assets | |
| Bookmarks from headings, and tagged PDF/UA-1 | |

Fagus's [paged media guide](https://fagus.niklasforst.de/docs/paged-media) shows each of these, and its [CSS reference](https://fagus.niklasforst.de/docs/css) lists every property and where Fagus differs from Chrome.

## Assets

A file that many pages use, like a logo, can be [mounted or uploaded once](assets.md) and then named by any page, or [sent in a ZIP](assets.md#send-a-library) with its folders. Send the others with the request, as `assets`. The service checks them before it lays anything out.

| Asset | Extensions | How the page uses it |
|---|---|---|
| Image | `png`, `jpg`, `jpeg`, `gif`, `svg`, `webp` | By file name, as `<img src="logo.png">` |
| Stylesheet | `css` | Where a `<link rel="stylesheet">` names it, or else after the page's own styles |
| Font | `ttf`, `otf`, `ttc`, `woff2` | By its family name in `font-family` |

Anything else in `assets`, like a `.js` file, gets a `400` that names the file. A request can hold at most 200 assets.

If a page names a file that wasn't sent and that the service doesn't hold, nothing shows there and there's no error. A `file://` or `http://` address shows nothing either, and nothing is read or fetched.

## Page layout

The page's CSS decides the layout, and A4 portrait is the default.

```css
@page {
  size: A4;
  margin: 20mm;
  @bottom-center { content: "Page " counter(page) " of " counter(pages) }
}
h2 { break-before: page }
```

`landscape=true` turns the default page to landscape, but an `@page { size }` rule in the page wins over it.

[`paperSize` and `margin`](https://rusticdoc.com/docs/guides/convert/#page-size-and-margins) work the other way round: they win over the page's `@page` rules, including `:first`, `:left`, `:right` and `:blank` ones, so one template can come out on A4 or on Letter. A named page's own rule, like `@page cover { size: A5 }`, still sets that page's size.

```bash
curl -F files=@invoice.html -F paperSize=Letter -F margin="0.5in 0.75in" \
  http://localhost:9027/v1/convert -o invoice.pdf
head -c4 invoice.pdf | grep -q %PDF
```

## HTML templates

An `.html` template is filled first and then laid out. Its values are [escaped for HTML](syntax.md#escaping).

```bash
cat > letter.html <<'EOF'
<p>Dear {{ name }},</p><p>Your order has shipped.</p>
EOF
curl -F template=@letter.html -F 'data={"name":"Amani"}' -F steps=convert \
  http://localhost:9027/v1/render -o letter.pdf
head -c4 letter.pdf | grep -q %PDF
```

## PDF/UA and PDF/A

`pdfua=true` on `/v1/convert`, or a `pdfua` step on `/v1/render`, makes Fagus write tagged PDF/UA-1 with bookmarks from the headings. The page needs a `<title>`, a language like `<html lang="en">`, and `alt` text on every image, empty for one that's only decoration. A page that lacks any of these gets a `422` that lists what's missing.

PDF/A and PDF/UA-2 are written by LibreOffice, so with `pdfa` or `pdfua=PDF/UA-2` set, HTML goes to LibreOffice instead and gets its layout limits. PDF/UA-2 needs a document title too, which LibreOffice takes from the page's `<title>`:

```bash
cat > page.html <<'HTML'
<!doctype html><html lang="en"><head><title>Quarterly report</title></head>
<body><h1>Quarterly report</h1><p>Sales grew.</p></body></html>
HTML
curl -F files=@page.html -F pdfua=PDF/UA-2 \
  http://localhost:9027/v1/convert -o report.pdf
grep -aqE 'pdfuaid:part(>|=")2' report.pdf
```

## Fonts

Fagus uses the same fonts as LibreOffice (the ones in the image, the ones in the mounted directory and the stored fonts), plus any sent as `fonts` or `assets`. See [fonts](https://rusticdoc.com/docs/guides/fonts/).

A family the service doesn't have falls back with no error, as Chrome falls back on Linux: Arial and Helvetica to Liberation Sans, Times New Roman to Liberation Serif, Calibri to Carlito, and anything else to the `sans-serif` family. `x-fonts-used` on the response names the fonts in the PDF.

## Choose LibreOffice instead

`htmlEngine=libreoffice` sends HTML to LibreOffice. LibreOffice ignores `assets` and only handles simple layouts. `htmlEngine=fulgur`, the name of the engine before Fagus, still works and means Fagus. Any other value gets a `400`.

## Limits

Fagus aims to print a page the way Chrome does, and its [compatibility notes](https://fagus.niklasforst.de/docs/css) list where it doesn't. Check a new template's output before you rely on it.

Layout runs in the same render workers that fill templates, so `RUSTICDOC_RENDER_WORKERS` and `RUSTICDOC_RENDER_MEMORY` apply to it. Fagus stops a page that needs more than half of a worker's memory. A page that's too large or complex to lay out fails with `413` or `422`, and the service carries on. In testing with a 256 MB limit, a 40,000-row table and 10 MB of text each got a `413` within half a second, and a page nested 20,000 levels deep converted. With the default 1 GB, the same table became 852 pages in under two seconds.
