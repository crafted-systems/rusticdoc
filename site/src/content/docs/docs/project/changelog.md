---
title: Changelog
description: What each rusticdoc release contains.
sidebar:
  order: 3
---

## Version numbers

rusticdoc follows [ZeroVer](https://0ver.org/), so its versions stay below 1.0. A new minor number, like 0.2.0, may change behaviour you rely on, and its entry here says what changed. A new patch number, like 0.1.1, fixes faults and may add features, without changing what works. Pin the exact version, and read the entry before you move to a new minor one.

## Unreleased

- `RUSTICDOC_ENGINE_MEMORY` no longer stops LibreOffice from working when it's set low. LibreOffice reserves much more address space than the memory it uses, and under a cap of `1GB` it could open no Word or Excel file, so every conversion answered `500 engine_failed`. Its workers are now capped at `2GB` at least. A lower value still applies to qpdf and pdfcpu, and the service says at start that LibreOffice got more. With no cap set, which is the default, nothing changes. See [configuration](/docs/reference/configuration/#engines-and-fonts).
- When a conversion fails under a cap in a way that running out of address space causes, the log line names the cap and `RUSTICDOC_ENGINE_MEMORY`, so the cause can be found from the log.

## 0.10.3

Released on 25 December 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.10.3`, for amd64 and arm64, and the same image is on Docker Hub as `craftedsystems/rusticdoc:0.10.3`.

- `/v1/templates/validate` and `rusticdoc validate` accept what a render accepts in two more cases. An inline `if` with no `else`, like `{{ drop("column") if not discount }}`, was reported as `value is undefined` when its condition was false. And `{% macro %}`, `{% with %}`, `{% filter %}`, `{% call %}` and a `{% set %}...{% endset %}` block in an Office template were reported as `unexpected end of input, expected end of block`. A value the data doesn't have, and a block left open, are reported as before.
- A chart in a DOCX or XLSX that has no theme part is drawn in full. LibreOffice showed its labels and legend with no bars, lines, slices or axes, because the chart left its colours to the theme. Such a chart now has Office's default colours written in. A template with a theme is unchanged. See [chart](/docs/templates/rich-content/#chart).
- The image leaves out GStreamer, which LibreOffice uses to play video and sound in a slide show. A conversion plays nothing, so a slide with a video or a sound converts as before, with its picture in place. An empty package, `rusticdoc-no-gstreamer`, provides the two package names, so `apt-get install` still works in an image built on this one.
- Fagus 1.5.1, tokio 1.55.0, quick-xml 0.43.0, zip 9.10.0, tracing 0.1.45, tracing-subscriber 0.3.24 and libc 0.2.192.

## 0.10.2

Released on 22 December 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.10.2`, for amd64 and arm64.

- `rusticdoc cloud` takes the API keys rusticdoc Cloud issues, `rd_live_` or `rd_test_` and a secret of letters and digits. Update to this version before you sign in with a new key. `rusticdoc cloud login` and `rusticdoc cloud status` no longer print a region.
- The image builds from the Dockerfile again. Debian's backports moved to a newer `libexttextcat-data` than LibreOffice there can use, so the install stopped. The library that goes with LibreOffice is now installed first.
- Fagus 1.4.1, aws-lc-rs 1.20.0, tokio 1.54.2, hyper-util 0.1.22, object_store 0.14.3, chrono 0.4.46, serde 1.0.230 and roxmltree 0.21.3.

## 0.10.1

Released on 16 December 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.10.1`, for amd64 and arm64.

- HTML converts to DOCX and ODT. A web page sent to `/v1/convert` with `to=docx` or `to=odt`, or an HTML template rendered with `steps=convert` and one of those formats, failed with `500 engine_failed`. LibreOffice opened the page as a Writer/Web document, which can only become PDF, HTML or text. It's now read by Writer's HTML import. Text, headings, tables, lists, links and colours carry over. Layout CSS such as flex, grid, table widths and `@page` rules doesn't, so start from a `.docx` template for a Word file that looks exactly as designed. See [convert](/docs/guides/convert/).
- pdfcpu is built with Go 1.27.5, which fixes three high-severity advisories in Go's standard library (GO-2026-7038, GO-2026-7051 and GO-2026-7052).
- lopdf 0.48, resvg 0.51, rcgen 0.14.12, getrandom 0.4.4 and hyper 1.13.1. SVG pictures in templates still read images only from data URLs, never from a path or an address, and use the same fonts.

## 0.10.0

Released on 9 December 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.10.0`, for amd64 and arm64.

Check loops over objects, and Office templates you render without data, before you upgrade: objects now follow the data's key order, and an Office template with tags and no `data` gets a `422` instead of coming back unchanged.

- Objects keep the order of the data. `{% for key, value in specs | items %}`, `items`, `keys()`, `values()` and `tojson` go through the keys as the JSON has them. Before, they came out sorted by key, so a template that relied on that order prints differently. Write `specs | dictsort` to keep sorting by key.
- `/v1/render` no longer returns an Office template unchanged when `data` is missing or `{}`. A DOCX, ODT, XLSX, ODS, PPTX or ODP with tags in it is rendered as a text template always was, so the first tag with no value gets a `422 template_error` that names it, and `undefinedAsEmpty=true` prints the missing values as nothing. Before, you got a `200` with the tags still in the file. This covers `/v1/render`, with a template you send or a stored one named by `templateId`, and `rusticdoc render`. An Office file with no tags still goes to the steps as you sent it, so `steps=convert` with a plain document works as before, and `/v1/convert` never reads tags. A template preview with empty `data` still draws an Office template as written.

- Templates can use other templates, called partials: `{% include "footer.txt" %}`, `{% import "money.txt" as money %}`, `{% from "address.txt" import block %}` and, in text templates, `{% extends "base.html" %}`. A name is a `partials` file part of the request, or a stored template's alias or id. `rusticdoc render` and `rusticdoc validate` read partials from the template's folder. Tags in comments and raw blocks don't count, `ignore missing` names may be missing, and validation warns when a sent part stands in for a stored template. Office templates refuse `extends`, and escape a partial's own text as they do a value. See [use other templates](/docs/templates/syntax/#use-other-templates).
- `t` takes named values, which fill `{name}` in the translation as they print (`{{` and `}}` write a brace), and `count`, which also picks the plural form, such as `items.one` or `items.few`, from CLDR's rules for the language, and is written as a number. `rusticdoc translate` lists one key per plural form, and validation warns about each plural form a language needs and the translations lack. See [plurals and values](/docs/templates/translations/#plurals-and-values-in-a-translation).
- `{% break %}` and `{% continue %}` work in text template loops. Office templates refuse them with a `422`, because leaving a loop early would drop the XML that closes its row or paragraph.
- Text, lists and objects have the methods Python's Jinja templates use, such as `name.upper()`, `notes.split(",")`, `rates.items()` and `rates.get("vat", 0)`.
- New functions `joiner()` and `cycler()`, and new filters `wordwrap`, `wordcount`, `center`, `striptags`, `urlencode`, `filesizeformat` and `xmlattr`.
- `rusticdoc cloud` reaches rusticdoc Cloud from the command line: sign in once with an API key, then render, validate and convert, manage stored templates, and read jobs and usage. The key is asked for with the input hidden or read from standard input, or from `RUSTICDOC_API_KEY` in CI, kept in the system's credential store and never printed. Releases now carry a `rusticdoc-cloud` agent skill beside the other two. See [the cloud from the command line](/docs/cloud/cli/).

## 0.9.0

Released on 7 December 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.9.0`, for amd64 and arm64.

Check for `htmlEngine=fulgur` before you upgrade: it now gets a `400`.

- `htmlEngine=fulgur`, the old name of the HTML engine, gets a `400` like any other unknown engine, in requests and in the CLI's `--html-engine`. Send `fagus`, or leave the field out, since Fagus is the default.

- A UBL invoice or credit note, like the result of the `ubl` step, says how many pages it carries in [`x-page-count`](/docs/guides/pipeline/#response-headers): the pages of every PDF inside it. Each UBL invoice in a ZIP has its count in `x-page-counts`. A service that meters by length can then count a UBL result. Before, the header was left out, and the ZIP gave a `0`. A UBL invoice whose PDFs can't all be counted, such as one carrying an encrypted PDF, goes out with no `x-page-count`, and a ZIP with one in it, or with an XML file over 48 MB, goes out with no `x-page-counts`.

- `serde_json` is updated to 1.0.157, which fixes RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## 0.8.0

Released on 6 December 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.8.0`, for amd64 and arm64.

E-invoices are a step of the conversion. A `convert` to PDF that a `factur-x` step follows exports PDF/A-3b, and so does `/v1/convert` with `facturxXml`, so a Factur-X or ZUGFeRD invoice no longer needs `pdfa=PDF/A-3b` in the request. [Make e-invoices](/docs/use-cases/e-invoices/) is a new guide, with an EN 16931 invoice XML template filled from JSON.

- `facturxTemplate` on `/v1/render` takes the invoice XML as a template and fills it with the same `data` as the document, so one request makes the PDF, the XML and the invoice that holds both.
- The `XRECHNUNG` profile embeds the XML as `xrechnung.xml`, on the render and convert routes, `/v1/pdf/factur-x` and `rusticdoc pdf facturx`.
- Requests that can't give a valid invoice get a `400` that says what to change. Before, they made a PDF that validators reject:
  - `factur-x` on a PDF that isn't PDF/A-3. Convert it first with `/v1/pdf/convert` and `pdfa=PDF/A-3b`, or put `convert` before `factur-x`.
  - A `pdfa` level other than `PDF/A-3b` with `factur-x`.
  - `convert`, `pdfa`, `pdfua` or `encrypt` after `factur-x`, which includes `userPassword` with `facturxXml` on `/v1/convert`.
- Embedding with another profile replaces the invoice already in the PDF, whichever of the two names it has.
- Merging PDFs that all declare the same PDF/A level keeps that level. Before, the merged file lost its PDF/A metadata, so `merge=true` with `facturxXml` on `/v1/convert` couldn't make a valid invoice.

More e-invoice and document standards:

- A `ubl` step attaches the PDF to a UBL 2.1 invoice or credit note, such as a Peppol BIS Billing 3.0 one, and returns the UBL XML. Send it as `ublXml`, or as `ublTemplate` to fill it from the request's `data`. A [sample Peppol template](/samples/e-invoice-ubl.xml) passes the EN 16931 rules.
- An `order-x` step embeds a purchase order in a PDF/A-3, as Order-X, with `orderxXml` or `orderxTemplate`, `orderxProfile` and `orderxDocumentType`. It keeps the rules of `factur-x`, and the two don't go in one request. There's a [sample order template](/samples/e-order.xml).
- `RUSTICDOC_EINVOICE_VALIDATOR_URL` names an EN 16931 validator that you run next to the service. It can be the KoSIT validator in daemon mode, or the one built on Mustang in `deploy/einvoice-validator`, which the Compose file starts with `--profile einvoice`. `validateXml=true` checks the XML a request embeds and refuses a failing one with a `422` and the report. `RUSTICDOC_EINVOICE_VALIDATOR_REQUIRED=true` checks every one. `/v1/xml/validate` checks one file.
- XML takes XAdES signatures at `b-b` or `b-t`, with the PDF signing keys. `sign` after `ubl` signs the UBL invoice inside its signature extension, and `/v1/xml/sign` signs one XML file. `/v1/xml/asic` puts files in an ASiC-E container with one signature over all of them, which is how a CII invoice is signed.
- `pdfa` takes `PDF/A-2u` and `PDF/A-3u`. The service checks that every font maps its text to Unicode before it declares the level. Factur-X and Order-X accept `PDF/A-3u`.
- `pdfua=PDF/UA-2` exports PDF/UA-2, which is PDF 2.0, alone or with `PDF/A-4`. `pdfua=true` still means PDF/UA-1. HTML goes to LibreOffice for PDF/UA-2.
- The `qr` filter makes EMVCo merchant-presented codes with `qrdata("emvco", ...)`, the format of Pix, PromptPay, DuitNow, QRIS and other national payment codes. The checksum is worked out for you.

LibreOffice workers start as many at a time as there are processors, and each takes conversions as soon as it is up, so the first conversion after a start on a small machine waits for one worker, not all of them.

For a service that hands out [template previews](/docs/guides/stored-templates/#preview-a-page) in front of rusticdoc. Nothing changes for a request that sends neither header and has a page of an ordinary shape.

- `X-Preview-Mark-Opacity` sets how strongly the `X-Preview-Mark` text is drawn, from `0.05` to `1`. It was a fixed `0.4`, and still is when the header isn't sent.
- `X-Preview-Max-Dpi` caps a preview's resolution, from `18` to `300`, whatever `width` or `dpi` the form asks for. A request past it is drawn at the cap, not refused, so a small page like a receipt comes back narrower than asked.
- A page much taller than it is wide gets the mark again for every 1.7 page widths of its height, up to eight times. Before, a very tall page had one line across its middle and the rest of it was bare. A4 and US Legal keep the one line.

## 0.7.0

Released on 5 December 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.7.0`, for amd64 and arm64.

HTML is laid out by [Fagus](https://fagus.niklasforst.de/docs) in place of Fulgur. Fagus is also written in Rust and needs no browser or network, and it aims to print a page as Chrome does. Pages come out differently, so check your HTML templates before you upgrade. Read the [HTML guide](/docs/guides/html/) for what it can do.

- Text in the `@page` margin boxes keeps its alignment, and a flex image with only its height set is drawn.
- Footnotes with `float: footnote`, running elements, and page references with `target-counter()` now lay out.
- `landscape=true` gives way to the page's own `@page { size }` rule, as the guide said. Fulgur turned the page anyway.
- `pdfua=true` on a page without a `<title>`, a language or `alt` text gets a `422` that lists what's missing, where it got a `500` that named only the language.
- A page that needs more than half of a render worker's memory gets a `413`.
- WebP images are accepted as assets.
- A stylesheet asset applies where the page links it. One the page doesn't link still goes after the page's own styles.
- The PDF's producer is Fagus.
- `htmlEngine=fagus` is the default. `fulgur` still works and means Fagus, in requests, the CLI and stored template settings.
- Building from source needs Rust 1.97.

A request can now set the size and margins of every page, over the document's own, on `/v1/convert`, `/v1/pdf/convert`, the render `convert` step and template previews:

- [`paperSize`](/docs/guides/convert/#page-size-and-margins) is a named size such as `A4` or `Letter`, or a width and a height such as `210mm 297mm`. With `landscape=true` the paper is turned.
- `margin` takes one to four lengths in CSS shorthand order.
- `fitToWidth` shrinks each sheet of a spreadsheet so its columns fit the page width, and lets it run on down.
- They win over an HTML page's `@page` rules and over Office page styles, so one template can come out on A4 or on Letter. Presentations keep their slide size.
- Margins that leave no room on the page get a `400`, as do `fitToWidth` and `singlePageSheets` together.

## 0.6.1

Released on 3 December 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.6.1`, for amd64 and arm64.

Three headers for a service that puts rusticdoc behind its own API. Nothing changes for a request that doesn't send them.

- A ZIP response says how many pages each of its files has in [`x-page-counts`](/docs/guides/pipeline/#response-headers), like `3,12,0`, so a caller that meters by length can count a batch or a split.
- [`X-Library-Scope`](/docs/guides/assets/#keep-libraries-apart-behind-a-proxy) keeps the asset and font libraries of one request apart from those sent under another name, so customers behind one API key can't name each other's by hash.
- [`X-Preview-Mark`](/docs/guides/stored-templates/#preview-a-page) draws a line of text across a template preview.

## 0.6.0

Released on 1 December 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.6.0`, for amd64 and arm64.

A request can bring the [fonts](/docs/guides/fonts/#send-a-font-library) its document is set in, as a ZIP of up to 200 TTF, OTF and TTC files in `fontLibrary`, or name one it sent recently with `fontLibraryHash`. No other request sees them, and no store is needed. `/v1/render`, `/v1/render/batch`, `/v1/convert`, `/v1/templates/validate` and the template previews take them.

- LibreOffice converts on a warm worker started with the library's fonts, which serves only requests that bring the same library. Unlike `fonts` files, a request doesn't wait for a worker of its own each time.
- Fulgur draws the library's families that an HTML page names.
- Validation counts the library's fonts as loaded, so they leave `missing_fonts` and `font_substitutes` and get no warning.
- A miss on `fontLibraryHash` gets `404 font_library_not_cached`. `RUSTICDOC_MAX_FONT_LIBRARY_SPACE`, 512 MB by default, bounds the disk the libraries take.
- A request that sends both `fonts` and `fontLibrary` gets a `400`.

## 0.5.0

Released on 1 December 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.5.0`, for amd64 and arm64.

A setting with a value the service can't parse now stops it from starting, where before the default stayed in place without a word. This changes what starts:

- A number, size or duration that doesn't parse, like `RUSTICDOC_RENDER_MEMORY=2g` or `RUSTICDOC_API_TIMEOUT=1m30s`, stops the service. The message names the variable, the value and the form it expects.
- Booleans accept `1`, `true`, `yes` or `on`, and `0`, `false`, `no` or `off`, in any case. `RUSTICDOC_DOWNLOAD_FROM_DISABLED=TRUE` now turns `downloadFrom` off, where it left it on. Any other value, like `y` or `enabled`, stops the service.

Check your settings against the [configuration reference](/docs/reference/configuration/#how-values-are-read) before you upgrade. `RUSTICDOC_LIBREOFFICE_MAX_JOBS`, `RUSTICDOC_SIGNING_TSA_ALLOW_HTTP` and `RUSTICDOC_SIGNING_OUTBOUND_ALLOW_PRIVATE` follow the same rules.

It also adds and fixes:

- `RUSTICDOC_MISSING_FONT_ADVICE` sets the sentence that ends validation's warning about a font the service lacks, or `none` leaves it out. A service that puts rusticdoc behind its own API can stop sending callers to `/v1/fonts` and a fonts directory they can't reach.
- Without `RUSTICDOC_STORE`, that warning no longer names `/v1/fonts`, which answers 501 then. It ends "Mount it in the fonts directory".
- The CLI's `--tsa-url` now follows `RUSTICDOC_SIGNING_TSA_ALLOW_HTTP`, as its help says. It was read only when `RUSTICDOC_SIGNING_TSA_URL` was set.

## 0.4.0

Released on 30 November 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.4.0`, for amd64 and arm64.

LibreOffice workers are [confined with Landlock](/docs/operate/security/#libreoffice) where the kernel has it: each reads and writes only its own directory, so a compromised LibreOffice can't read other requests' files. `RUSTICDOC_LIBREOFFICE_SANDBOX_DISABLED` turns it off.

Fonts the service lacks get the same stand-in in Word and HTML documents, and you can choose the stand-in. These change output, so documents that name these fonts look different:

- HTML pages follow the stand-ins LibreOffice uses. A page that names Times New Roman, Arial, Calibri or a Chinese, Japanese or Korean Windows font now gets Liberation Serif, Liberation Sans, Carlito or the right Noto CJK variant, where it got Noto Sans.
- More common fonts get a [stand-in of the same style](/docs/guides/fonts/#stand-ins-in-the-image): Aptos, Trebuchet MS, Verdana and other sans-serif fonts get Noto Sans or Liberation Sans, Consolas and other monospace fonts get Liberation Mono, and Georgia, Garamond and other serif fonts get Noto Serif. Before, LibreOffice drew most of them in Noto Serif.
- Validation lists Segoe UI and the Chinese, Japanese and Korean Windows fonts in `missing_fonts`, because their stand-ins don't keep their widths. Arial MT maps to Liberation Sans.

An HTML template or page converted to `html` or `eml` changes too: it no longer goes through LibreOffice, which rewrote its markup. It comes back as written, with its assets inside it, and `htmlEngine` doesn't apply.

It also adds:

- [`to=eml`](/docs/guides/email/) turns a document or an HTML template into an email ready to send: a MIME message with the HTML, its images attached by `cid:`, a plain-text part, and the page's `<title>` as the subject. It works on `/v1/convert`, in a `convert` step and in the CLI.
- `to=html` returns one file with its images inside as `data:` URIs. Before, the pictures of a document LibreOffice exported were lost, because only the page came back.
- `RUSTICDOC_FONT_RULES_DIR`, `/font-rules` in the image: a directory of fontconfig rules that [map a font to a stand-in](/docs/guides/fonts/#map-a-font-to-a-stand-in). Both engines and validation follow it, and reload sees a change to it.
- `POST /v1/fonts/reload` returns `ignored_rules`, the files in that directory fontconfig skips because their names don't start with a digit or end in `.conf`.
- Validation returns `font_substitutes`: each font a template names that isn't loaded, what draws it, whether it keeps the widths, and whose rule chose it.
- When a check finds an undefined value, it suggests a name that differs only in case, such as `customer.name` for `{{ Customer.Name }}`. Names stay case-sensitive.

## 0.3.1

Released on 25 November 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.3.1`, for amd64 and arm64. Nothing that worked in 0.3.0 changes.

- A request can bring the [assets](/docs/guides/assets/#send-a-library) its template and pages name, as a ZIP in `assetLibrary`, or name one it sent recently with `assetLibraryHash`. `asset()` finds them, no other request sees them, and no store is needed. `RUSTICDOC_MAX_ASSET_LIBRARY_SPACE`, 512 MB by default, bounds the disk they take.

## 0.3.0

Released on 25 November 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.3.0`, for amd64 and arm64.

Barcodes that are unlikely to scan are now refused, so check the templates that print them before you upgrade. These change from 0.2.0:

- A barcode whose colour has a contrast below 3:1 against its background is refused, for every symbology. So are bars lighter than their background, unless `invert=true`.
- A QR code whose modules would print smaller than 0.25 mm is refused.
- Barcodes are drawn as SVG, with the PNG they used to be beside it, so a DOCX, XLSX or PPTX holds `richN.svg` next to each barcode's `richN.png`. Codes stay sharp when printed large, and LibreOffice's PDF has them as vectors.
- A barcode has alt text that describes its kind, such as `QR code`, unless it's given its own.
- With a store, `/ready` also waits for the replica's copy of the stored assets.
- `deploy/kubernetes.yaml` calls its `font-copy` volume `store-copy`, and gives it 4 GiB, because it holds the assets too.

Images and stylesheets can be [assets](/docs/guides/assets/) the service holds, so a logo no longer has to travel with every request:

- Mount a directory at `/assets`, or wherever `RUSTICDOC_ASSETS_DIR` points. Changes in it need no reload.
- Upload one file or a ZIP to `POST /v1/assets` when there's a store, and list, download and delete with `GET` and `DELETE`. Every replica gets a copy, and `RUSTICDOC_MAX_STORED_ASSETS`, `RUSTICDOC_MAX_ASSET_STORAGE` and `RUSTICDOC_ASSET_CACHE_DIR` bound and place it.
- HTML pages name an asset in `src`, `url()` or `<link rel="stylesheet">`, and Office templates with `{{ asset("logo.png") | image }}` or `barcode`'s `logo`.

It also adds and fixes these:

- QR codes take [styles](/docs/templates/rich-content/#qr-code-styles): `style` (`square`, `dots`, `rounded`), `module_scale`, `eye` and `eye_center` shapes, `eye_color`, `eye_center_color` and linear or radial `gradient`s.
- A QR code can carry a [logo](/docs/templates/rich-content/#logos) in a hole cut from its modules, with `logo` and `logo_size`. The version grows until the logo fits what the error correction restores, which defaults to `H` with a logo.
- `label` prints a line under a QR code, and `version` fixes its size.
- `gs1-qr` draws GS1 element strings as a QR code with FNC1, and `swissqr` draws the [Swiss QR-bill](/docs/templates/rich-content/#swiss-qr-bill)'s code, 46 mm with its cross.
- [`qrdata`](/docs/templates/filters/#qrdata) builds and checks the text for Wi-Fi, vCard and MECARD contacts, email, phone, text messages, places, events, SEPA transfers (EPC), Swiss QR-bills and GS1 Digital Links. It works in every template.
- `image` and `barcode` take [`alt`](/docs/templates/rich-content/#alt-text) for screen readers, in every format.
- The [`chart`](/docs/templates/rich-content/#chart) filter draws `area` and `scatter` charts, in every Office format.
- A PDF response says how many pages it has in [`x-page-count`](/docs/guides/pipeline/), up to 32 MB.
- `url` is updated to 2.5.9, which fixes RUSTSEC-2026-0592.

## 0.2.0

Released on 16 November 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.2.0`, for amd64 and arm64.

Authentication is now one API key that can do everything. The service won't start while a [removed setting](/docs/reference/configuration/#removed-settings) is set, so check your configuration before you upgrade.

- `RUSTICDOC_API_KEY` replaces `RUSTICDOC_API_KEYS`. The key uploads fonts, signs with any signing key and sees where the store is in `/health`. Admin and tenant keys, basic authentication, OpenID Connect and `RUSTICDOC_SIGNING_ALLOW` are gone. See [authentication](/docs/guides/authentication/).
- Stored templates, aliases and background jobs are one shared set, and `RUSTICDOC_STORE_SCOPE` is gone. [Move templates stored by an earlier version](/docs/guides/stored-templates/#templates-stored-by-an-earlier-version) to keep using them. Background jobs started before the upgrade can't be fetched after it.
- Webhooks are signed with `RUSTICDOC_WEBHOOK_SECRET` itself. With an API key set, receivers need the [signing key](/docs/guides/webhooks/#the-signing-key) that `rusticdoc webhook-secret` prints, and its `--api-key` option is gone.
- `RUSTICDOC_MAX_ASYNC_JOBS` is the only limit on webhook and background jobs, and defaults to `8` instead of `32`.
- Nothing derived from the key is logged or stored. The log's `caller` reads `key`, and jobs are stored under `jobs/shared/`.

It also adds and fixes these:

- `RUSTICDOC_ENGINE_MEMORY` caps the memory of each qpdf, pdfcpu and LibreOffice process. It's off by default.
- The `html` filter strikes through `del` and `strike`, as it does `s`.
- Webhooks, `downloadFrom`, timestamp authorities and revocation checks refuse three more IPv6 ranges that aren't global: `2001::/23`, `3fff::/20` and `5f00::/16`.
- pdfcpu in the image is built with Go 1.27.4, which fixes GO-2026-6859.

## 0.1.4

Released on 11 November 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.1.4`, for amd64 and arm64.

- The agent skills are attached to the release as `.skill` files, next to the CLI archives.
- A link on the site opens on the first click.
- The wordmark sets "doc" in the mark's blue.

## 0.1.3

Released on 11 November 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.1.3`, for amd64 and arm64.

- `POST /v1/templates/variables` lists the data a template sent as a file reads, and `POST /v1/templates/preview` draws a page of one as a PNG. They answer as the routes for stored templates do and need no store. See [stored templates](/docs/guides/stored-templates/#see-what-a-template-reads).
- Agent skills in [`skills/`](https://github.com/crafted-systems/rusticdoc/tree/main/skills) teach AI assistants to write, check and render templates and to call the API. See [skills](/docs/ai/skills/).
- The site serves the docs for language models at [`/llms.txt`](/llms.txt) and [`/llms-full.txt`](/llms-full.txt).
- Moving between pages of the site no longer waits on the network to recheck its stylesheets, or shows an empty page while the next one loads.

## 0.1.2

Released on 11 November 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.1.2`, for amd64 and arm64.

This release limits what one caller can make the service spend. The faults it fixes let a caller use memory, CPU or storage that every caller shares. None let a caller past authentication or into another caller's data. It refuses a few things that 0.1.1 accepted:

- `GET /v1/templates/{id}/variables` answers `422` for a template with more than 10,000 variable paths, or a path more than 64 parts deep.
- A template whose XML is nested more than 256 deep is refused.
- An overlay image above 25 million pixels is refused.
- `RUSTICDOC_MAX_JOB_STORAGE`, `5GB` by default, limits the background-job results one caller holds at a time. A job whose result would go past it fails with `quota_exceeded`.
- `/health` shows where the store is to admins only.

It also changes these:

- A listing of a PDF's form fields stops at 16 MiB, and fields that inherit their options share them.
- At most four preview pages are drawn at once.
- Stopping LibreOffice stops its whole process group, so no `soffice.bin` is left behind.
- LibreOffice's error output is logged a line at a time, as a field of the log line.
- The service warns at every start about a key shorter than 16 characters.
- The image leaves out `mount` and the parts of GnuPG beyond `gpg`. Nothing in it runs them.
- Each release installs Debian's packages as they are that day, and CI scans the image for findings that have a fix. [Check the image you run](/docs/operate/security/#check-the-image-you-run) has the numbers.
- The Rust dependencies are newer, among them minijinja 3.1.0, resvg 0.49 and zip 9.4.2.

## 0.1.1

Released on 10 November 2026. The image is `ghcr.io/crafted-systems/rusticdoc:0.1.1`, for amd64 and arm64.

- The repository is now [crafted-systems/rusticdoc](https://github.com/crafted-systems/rusticdoc) and it's public. The image is published as `ghcr.io/crafted-systems/rusticdoc`.
- `{% col for … %}` repeats cells across a row in XLSX, and formulas in the row follow the copies.
- `excel_date` turns a date into the number a spreadsheet stores, so a cell can hold a real date.
- `signature=renew` on `/v1/pdf/sign`, and `rusticdoc pdf sign --renew`, renew the timestamp of a file signed at B-LTA.
- The generated TypeScript and Go SDKs compile. They didn't in 0.1.0.
- A row with many column loops fills in time that follows the cells it makes. Before, a template built for the purpose could make it take far longer.

## 0.1.0

Released on 9 November 2026. This is the first release. Its image was never public, so start from 0.1.1.

### Templates

- `{{ }}` tags, `{% for %}`, `{% if %}` and filters in DOCX, ODT, XLSX, ODS, PPTX and ODP, in PDF form fields and annotations, and in text formats (`.txt`, `.md`, `.html`, `.csv`, `.xml`, `.json`, `.svg`).
- Tags split across runs by Word still work, and a loop around a table row or a paragraph repeats it.
- Templates typed in Word, Excel and PowerPoint for Mac open there without a repair prompt once filled. Filled workbooks drop Excel's calculation chain, a loop across two shapes on one slide repeats the slide, and charts and pictures in an unmoved placeholder take the position its layout gives it.
- The same template and data give the same bytes on every run and on amd64 and arm64, except for PDFs from LibreOffice, which it dates itself and lays out to within hundredths of a point.
- Filters for currency, dates and translations, and for images, barcodes, hyperlinks, colours, a safe subset of HTML, native charts and page breaks.
- `POST /v1/templates/validate` and `rusticdoc validate`, which list every problem in a template against sample data.
- Values escaped by file type in `.html`, `.htm`, `.xml`, `.svg` and `.json` templates.
- `data` and `ctx` sent as text or as a file, with any file name and in any position.
- A whole sheet repeated per element of a list in XLSX and ODS with `{% sheet for … %}`, row loops nested in other row loops, and formulas, print areas, tables and charts that follow the copies, in ODS as well as XLSX.
- Settings read from custom document properties as well as `{% settings %}`.
- Native charts in ODT, ODS and ODP, and shapes that move along a loop in PowerPoint with `shift`.
- Rendering takes macros, OLE objects and ActiveX controls, external links and links to private addresses out of every output, unless the request keeps them with `keep`.
- `undefinedAsEmpty`, to print values missing from the data as nothing for one request.
- Calculation helpers: `avg`, `ceil`, `floor`, `words`, `truncate`, `unaccent`, `pad_left`, `pad_right`, date arithmetic with `date_add`, `date_sub`, `start_of`, `end_of` and `date_diff`, `duration`, `now()`, and the `empty` test. New pages on [calculations](/docs/templates/calculations/) and [conditions](/docs/templates/conditions/).
- Translations and formatting by language: `lang`, `translations`, `timezone` and `currency` request fields, dictionaries in `RUSTICDOC_TRANSLATIONS_DIR`, fallback from a region to its language, numbers, money and dates written by CLDR for 62 languages, IANA time zones, a `number` filter, and `t`, `date`, `currency` and `{% settings %}` in text templates and PDF tags. A template that sets `lang` now formats numbers, money and dates for that language. `rusticdoc translate` lists a template's keys in a dictionary file.
- Validation reports fonts a template names that the service lacks, and keys without a translation in the language asked for.
- `drop()` removes the paragraph, row, column, table, picture, chart, shape, slide or sheet that holds it, on a condition, in every Office format where that element exists. See [remove an element](/docs/templates/office/#remove-an-element).
- Placeholder pictures: a picture in the template whose alt text holds an `image` or `barcode` tag keeps its frame, position and effects, with `fit` set to `contain`, `cover`, `width` or `stretch`. Images may be PNG, JPEG, GIF, WebP or SVG, which is cleaned and given a PNG fallback.
- Fifteen barcode symbologies, adding Data Matrix, PDF417, Aztec, Code 93, UPC-A, UPC-E, ITF, ITF-14, Codabar and GS1-128, with text under linear codes, colours, quiet zone, rotation, error correction and exact sizes.
- `color` can be set on a paragraph, table cell, table row or shape, as a text or background colour.

### Conversion and PDF

- LibreOffice conversion through a warm worker pool.
- HTML to PDF with Fulgur, without a browser: CSS layout with `@page` rules, page counters and margin boxes, images, stylesheets and fonts sent as `assets`, and tagged PDF/UA. It runs in the render workers and fetches nothing. `htmlEngine=libreoffice` keeps LibreOffice, and `rusticdoc convert --asset` does the same on the command line.
- An image of about 300 MB to download. Noto Serif CJK and LibreOffice's gallery, wizards and spare icon themes are left out, and Windows Chinese, Japanese and Korean font names map to the matching Noto Sans CJK variant.
- `POST /v1/render`, one multipart request for template, data and steps in order.
- `POST /v1/render/batch`, one template per element of an array, returned as a ZIP.
- `POST /v1/convert`, for one or more files.
- PDF operations under `/v1/pdf/*`: merge, split, rotate, flatten, optimize, encrypt, convert, watermark, stamp, overlay, sign, embed, Factur-X, metadata, bookmarks, and form fields and filling.
- `lopdf`, qpdf and pdfcpu as PDF engines.
- Cryptographic PDF signatures from PAdES B-B to B-LTA: `signature=certificate` on `/v1/pdf/sign`, a `sign` step on `/v1/render` that can be visible, and `rusticdoc pdf sign`. Timestamps from a timestamp authority you trust, revocation data in a DSS and a document timestamp, certification with DocMDP, named keys each with its own callers, and keys in a PKCS#11 token. RSA or ECDSA P-256. Without a key, signing returns `503` and the image signature works as before.
- Text in any script drawn into PDF form fields and annotations, shaped and in subset fonts.
- An `underlay` step that lays a rendered document over a base PDF, like a letterhead.

### Service

- Authentication with API keys, basic auth or OpenID Connect.
- Webhooks with per-caller HMAC signatures.
- Stored templates and uploaded fonts on S3-compatible storage or a shared volume, with several replicas on one store.
- An OpenAPI description at `/openapi.json`.
- JSON request bodies for renders by stored template, template aliases with versions, a template's variables, page previews as PNG, and background jobs polled at `/v1/jobs/{id}` with `Prefer: respond-async`.
- Tenants whose keys can be replaced without losing their templates, and admin rights for basic-auth and OpenID Connect users.
- JSON logs with access and audit lines, Prometheus metrics including the LibreOffice queue, worker restarts and template cache hits, and `/health` and `/ready`.
- A client that hangs up stops its conversion and frees its place in the queue.

### Security

- Client templates evaluated in a separate worker process with its own limits.
- Limits on input before it expands, on connections, and on what one caller can hold.
- Engines started with no secrets in their environment, and `/proc` entries closed to them.
- Documents that can't reach the network, checked by `make outbound`.
- A limit on what one conversion may write to disk, checked by `make disk`.
- A hardened image, `deploy/compose.yaml` and `deploy/kubernetes.yaml`.

### CLI

- The same binary as the service: `render`, `convert`, `validate`, `translate`, `pdf`, `engines`, `openapi`, `serve`, `health` and `webhook-secret`.
- Downloads for Linux (x86-64 and ARM64) and macOS (Apple silicon and Intel), attached to the GitHub release with checksums. See [download it](/docs/start/install/#download-it).

### Not in this release

See [known limits](/docs/project/known-limits/). No SDK is published.
