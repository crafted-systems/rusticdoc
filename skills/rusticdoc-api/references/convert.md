# Convert documents

<!-- Generated from site/src/content/docs/docs/guides/convert.md by site/scripts/generate-skills.mjs. Do not edit. -->

Convert one or more uploaded documents with LibreOffice, or HTML with Fagus, and merge or finish the result with PDF options.

To convert a finished Word, Excel or PowerPoint file to PDF, upload it in the `files` field of `POST /v1/convert`. rusticdoc uses LibreOffice for these files. If the document still needs values from JSON, [fill the template and convert it in one request](https://rusticdoc.com/docs/start/quickstart/) with `POST /v1/render` and `steps=convert`.

For HTML to PDF, rusticdoc uses [Fagus](https://rusticdoc.com/docs/guides/html/). For HTML to `html` or `eml`, it [packs the HTML with its images](https://rusticdoc.com/docs/guides/email/).

```bash
curl -F files=@report.docx http://localhost:9027/v1/convert -o report.pdf
head -c4 report.pdf | grep -q %PDF
```

## Formats

`to` sets the output format, and defaults to `pdf`.

| `to` | Output |
|---|---|
| `pdf` | PDF |
| `docx`, `odt` | Word processing |
| `xlsx`, `ods` | Spreadsheets |
| `pptx`, `odp` | Presentations |
| `html` | One web page, with its images inside. See [HTML and email](https://rusticdoc.com/docs/guides/email/) |
| `eml` | An email ready to send, with its images attached and a text part. See [HTML and email](https://rusticdoc.com/docs/guides/email/) |
| `txt` | Plain text. It's for word processing files, and a spreadsheet or presentation gets `500 engine_failed` |

```bash
curl -F files=@sheet.xlsx -F to=ods \
  http://localhost:9027/v1/convert -o sheet.ods
head -c2 sheet.ods | grep -q PK
```

Any other value of `to`, like `rtf` or `png`, gets a `400`.

```bash
curl -F files=@invoice.docx -F to=txt \
  http://localhost:9027/v1/convert -o invoice.txt
grep -q 'Total due' invoice.txt
```

LibreOffice decides what can become what. A pair it can't do, like `report.docx` to `xlsx` or a PDF to `docx`, fails with `500 engine_failed`, and you'll find the reason in the log under the request id. See [errors](errors.md).

HTML going to `docx` or `odt` is read by LibreOffice's Writer HTML import. Text, headings, tables, lists, links and colours carry over. Layout CSS such as flex, grid, table widths, text alignment set by class and `@page` rules does not, so the result is plainer than the PDF Fagus lays out. For a Word file that looks exactly as designed, start from a `.docx` template.

Inputs are chosen by extension, from a list of about 130 that includes the Office and OpenDocument families, `rtf`, `csv`, `txt`, `html`, `xml`, `epub`, `pdf` and common image formats. Anything else, like `.json` or `.md`, gets a `400` that says `is not a file type this service converts`.

Fagus isn't a browser, and there's no route that renders a URL. See [HTML to PDF](https://rusticdoc.com/docs/guides/html/).

A conversion that writes more than `RUSTICDOC_LIBREOFFICE_MAX_DISK` to disk (512 MB by default) is stopped and returns a `400`, so one document can't fill the temporary directory. The other conversions carry on.

## Several files

Send `files` more than once and the results come back as a ZIP, with one output per input.

```bash
curl -F files=@report.docx -F files=@deck.pptx \
  http://localhost:9027/v1/convert -D headers.txt -o converted.zip
head -c2 converted.zip | grep -q PK
grep -qi 'filename="converted.zip"' headers.txt
```

The ZIP holds `report.pdf` and `deck.pdf`. `outputFilename` names the ZIP, and the entries keep their own names.

A request with one file gets the usual time limit, `RUSTICDOC_API_TIMEOUT`, which is 30 seconds by default. A request with several gets `RUSTICDOC_BATCH_TIMEOUT` for all of them together, 5 minutes by default, and each file still has the usual limit.

## Merge

`merge=true` converts each file to PDF, then joins them in the order you sent them.

```bash
curl -F files=@report.docx -F files=@deck.pptx \
  -F merge=true -F outputFilename=bundle \
  http://localhost:9027/v1/convert -D headers.txt -o bundle.pdf
head -c4 bundle.pdf | grep -q %PDF
grep -qi 'filename="bundle.pdf"' headers.txt
```

Without `outputFilename`, the result takes the first file's name. Merging needs `to=pdf`, so `merge=true` with `to=docx` gets a `400`.

## Conversion options

These apply when the output is a PDF, and LibreOffice ignores them otherwise. Apart from `pdfa`, `paperSize`, `margin`, `nativePageRanges`, `password`, `quality` and `maxImageResolution`, they're booleans: `true` or `1`, `false` or `0`. Anything else gets a `400`.

| Field | Default | What it does |
|---|---|---|
| `pdfa` | None | Exports as `PDF/A-1b`, `PDF/A-2b`, `PDF/A-2u`, `PDF/A-3b`, `PDF/A-3u` or `PDF/A-4`. The "u" levels also promise that all text maps to Unicode, which the service checks |
| `pdfua` | `false` | Exports as PDF/UA. `true` or `PDF/UA-1` gives PDF/UA-1. `PDF/UA-2` gives PDF/UA-2, which is PDF 2.0, so it goes with `PDF/A-4` or no PDF/A level |
| `landscape` | `false` | Turns every page to landscape first |
| `paperSize` | The document's | Gives every page this size. See [page size and margins](#page-size-and-margins) |
| `margin` | The document's | Gives every page these margins |
| `fitToWidth` | `false` | Shrinks each sheet so its columns fit the page width (spreadsheets) |
| `nativePageRanges` | All | Pages to export, like `1-3,5` |
| `password` | None | Opens a protected input. A wrong password, or one sent with an unprotected file, fails with `500 engine_failed` |
| `exportFormFields` | `true` | Exports form fields as PDF form fields |
| `allowDuplicateFieldNames` | `false` | Allows two form fields with one name |
| `exportBookmarks` | `true` | Exports headings as an outline |
| `exportBookmarksToPdfDestination` | `false` | Exports bookmarks as named destinations |
| `exportPlaceholders` | `false` | Exports placeholder fields |
| `exportNotes` | `false` | Exports comments as PDF annotations |
| `exportNotesPages` | `false` | Exports speaker notes pages (presentations) |
| `exportOnlyNotesPages` | `false` | Exports only the notes pages (presentations) |
| `exportNotesInMargin` | `false` | Exports comments in the margin (Writer) |
| `exportHiddenSlides` | `false` | Includes hidden slides |
| `convertOooTargetToPdfTarget` | `false` | Rewrites links to OpenDocument targets as PDF targets |
| `exportLinksRelativeFsys` | `false` | Exports links to files as relative |
| `skipEmptyPages` | `false` | Leaves out automatically inserted blank pages |
| `addOriginalDocumentAsStream` | `false` | Embeds the source document in the PDF |
| `singlePageSheets` | `false` | One page per sheet (spreadsheets) |
| `losslessImageCompression` | `false` | Compresses images without loss |
| `quality` | `90` | JPEG quality, 1 to 100 |
| `reduceImageResolution` | `false` | Lowers image resolution to `maxImageResolution` |
| `maxImageResolution` | `300` | `75`, `150`, `300`, `600` or `1200` DPI |

```bash
curl -F files=@report.docx -F pdfa=PDF/A-2b -F nativePageRanges=1 \
  http://localhost:9027/v1/convert -o report.pdf
grep -aq pdfaid report.pdf
```

`/v1/convert` doesn't refresh indexes and tables of contents before exporting, so update them in the document before you send it.

### Page size and margins

`paperSize` and `margin` replace the page setup the document was saved with, so one document or template can come out on A4 or on Letter.

- `paperSize` is `A3`, `A4`, `A5`, `B4`, `B5`, `JIS-B4`, `JIS-B5`, `Letter`, `Legal`, `Ledger` or `Tabloid`, in any case, or a width and a height such as `210mm 297mm`. Each side is 10 mm to 2 m.
- `margin` takes one to four lengths, in the order of the CSS `margin` shorthand: `20mm` for every side, `1in 0.75in` for top and bottom then left and right, or `10mm 15mm 20mm 15mm` for top, right, bottom and left. Each is at most 500 mm.
- Lengths are in `mm`, `cm`, `in`, `pt` or `px`, where `px` is 1/96 in. A bare `0` needs no unit.
- With `landscape=true`, the paper is turned so it is wider than tall.
- Margins that leave no room on the page get a `400`, as do `fitToWidth` and `singlePageSheets` together.

```bash
curl -F files=@report.docx -F paperSize=Letter -F margin=1in \
  http://localhost:9027/v1/convert -o report.pdf
head -c4 report.pdf | grep -q %PDF
```

The text reflows to the new page, as it would if you changed the page setup in Word. Presentations keep their slide size and margins. For HTML, these fields win over the page's `@page` rules; see [HTML to PDF](https://rusticdoc.com/docs/guides/html/#page-layout).

## Finish the result in one request

`/v1/convert` also runs PDF steps from fields you send, in this fixed order after conversion: merge, split, watermark, stamp, rotate, flatten, optimize, bookmarks, metadata, embed, Factur-X or Order-X, UBL, encrypt.

| To run | Send |
|---|---|
| Split | `splitMode` and `splitSpan`, optionally `splitUnify` |
| Watermark, stamp | `watermarkSource` or `stampSource`, with the fields in [the pipeline guide](pipeline.md#watermark-and-stamp-fields) |
| Rotate | `rotateAngle`, optionally `rotatePages` |
| Flatten | `flatten=true` |
| Optimize | `optimizeImages=true`, or any `imageQuality`. The value isn't used on this route |
| Bookmarks, metadata | `bookmarks`, `metadata` as JSON |
| Embed | `embeds` files, optionally `embedsMetadata` |
| Factur-X | `facturxXml` file, optionally `facturxConformanceLevel`. The PDF is exported as PDF/A-3b, and encryption can't be added. See [make e-invoices](https://rusticdoc.com/docs/use-cases/e-invoices/) |
| Order-X | `orderxXml` file, optionally `orderxProfile` and `orderxDocumentType`. The PDF is exported as PDF/A-3b |
| UBL | `ublXml` file. The result is the UBL invoice with the PDF inside |
| Encrypt | `userPassword` or `ownerPassword` |

```bash
curl -F files=@report.docx \
  -F watermarkSource=text -F watermarkExpression=DRAFT \
  -F 'metadata={"Title":"Quarterly report"}' -F userPassword=open-sesame \
  http://localhost:9027/v1/convert -o report.pdf
head -c4 report.pdf | grep -q %PDF
```

These steps need a PDF, so with `to=odt` they get a `400`. To choose your own order, use [`/v1/render`](pipeline.md).

## Fonts and other parts of the form

`fonts` files and a `fontLibrary` apply to this request alone (see [fonts](fonts.md#send-a-font-library)), and `assets` and `htmlEngine` apply to HTML (see [HTML to PDF](https://rusticdoc.com/docs/guides/html/)). `downloadFrom` works here the way it does in [the pipeline guide](pipeline.md#form-fields), and a [webhook](webhooks.md) header works here too.

The response headers are the same as on [`/v1/render`](pipeline.md#response-headers).
