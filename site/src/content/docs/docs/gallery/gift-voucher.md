---
title: Gift voucher template
seoTitle: "Gift voucher template for Word with its own fonts, as a PDF"
description: A Word gift voucher on landscape A5, set in two fonts the service doesn't have. The fonts travel with the request as a font library, and the page shows the PDF with and without them.
sidebar:
  order: 13
  label: Gift voucher
---

A gift voucher from a bookshop in Nairobi, on a landscape A5 page. It is set in DM Serif Display and Titillium Web, and neither font is in the service's image. The request brings both in a ZIP, as its [font library](/docs/guides/fonts/#send-a-font-library), so the PDF comes out in the shop's own type and nothing has to be installed first.

![A gift voucher for 5,000 shillings from a bookshop, with the shop's name and the amount in a serif display font, a voucher code, two dates and a QR code](../../../../assets/gallery/gift-voucher.png)

## Download

- [gift-voucher.docx](/samples/gallery/gift-voucher.docx), the Word template
- [gift-voucher.fonts.zip](/samples/gallery/gift-voucher.fonts.zip), the four font files and their licences
- [gift-voucher.json](/samples/gallery/gift-voucher.json), the data that fills it
- [gift-voucher.pdf](/samples/gallery/gift-voucher.pdf), the PDF rusticdoc makes of them

The ZIP holds DM Serif Display, regular and italic, and Titillium Web, regular and bold. Both families are published under the [SIL Open Font License 1.1](https://openfontlicense.org/), which lets anyone use, share and embed them. The files are the ones in the [Google Fonts repository](https://github.com/google/fonts), unchanged, and each family's licence text is in the ZIP beside it.

## Render it

Fetch the files:

```bash
curl -O https://rusticdoc.com/samples/gallery/gift-voucher.docx
curl -O https://rusticdoc.com/samples/gallery/gift-voucher.fonts.zip
curl -O https://rusticdoc.com/samples/gallery/gift-voucher.json
```

On [your own container](/docs/start/quickstart/), send the ZIP in `fontLibrary`:

```bash test
curl -F template=@gift-voucher.docx -F "data=<gift-voucher.json" \
  -F fontLibrary=@gift-voucher.fonts.zip -F steps=convert \
  http://localhost:9027/v1/render -D headers.txt -o gift-voucher.pdf
grep -i "^x-fonts-used" headers.txt
```

The last line prints the fonts the PDF names, and all four are from the ZIP:

```text
x-fonts-used: DMSerifDisplay-Italic, DMSerifDisplay-Regular, TitilliumWeb-Bold, TitilliumWeb-Regular
```

On rusticdoc Cloud an organisation keeps its fonts, so upload the ZIP once and leave it out of every request after that. Uploading takes a live key and the [Starter plan or above](/docs/cloud/differences/#what-the-cloud-refuses-or-limits):

```bash
curl https://api.rusticdoc.com/v1/fonts \
  -H "Authorization: Bearer $RUSTICDOC_LIVE_KEY" \
  -F file=@gift-voucher.fonts.zip

curl https://api.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@gift-voucher.docx -F "data=<gift-voucher.json" \
  -F steps=convert -o gift-voucher.pdf
```

## Without the fonts

A conversion doesn't fail when a font is missing. It draws the text in a stand-in, here Noto Serif, and the lines break in other places:

![The same voucher drawn in a fallback serif font: the letters are wider and the footer text wraps differently](../../../../assets/gallery/gift-voucher-without-fonts.png)

[Validation](/docs/guides/fonts/#find-fonts-a-template-needs) says so before anything is rendered. Without the ZIP it names both families:

```bash test
curl -F template=@gift-voucher.docx -F "data=<gift-voucher.json" \
  http://localhost:9027/v1/templates/validate | jq -c .missing_fonts
```

```json
["DM Serif Display","Titillium Web"]
```

With the ZIP in `fontLibrary`, the same request answers with an empty list, because a library's fonts count as loaded:

```bash test
curl -F template=@gift-voucher.docx -F "data=<gift-voucher.json" \
  -F fontLibrary=@gift-voucher.fonts.zip \
  http://localhost:9027/v1/templates/validate \
  | jq -e '.missing_fonts == [] and .font_substitutes == []'
```

## What the template uses

The fonts need no tag. The template is set in them in Word, as any document is, and the font library supplies the files. These tags are copied from the template, each followed by what it does.

```text wrap
{{ currency }} {{ value | number(0) }}
```

Prints `KES 5,000`. [`number(0)`](/docs/templates/filters/#number) groups the thousands and leaves the cents out.

```text wrap
{% if message is not empty %}“{{ message }}”{% else %}{{ drop("paragraph") }}{% endif %}
```

The message is optional. When the data has none, [`drop("paragraph")`](/docs/templates/office/#remove-an-element) removes the paragraph, so no empty line is left in the middle of the voucher.

```text wrap
{{ code[:4] }} {{ code[4:8] }} {{ code[8:] }}
```

Prints the twelve characters of the code in fours, `KM7Q 4T9X WB2D`, which is easier to read out at a till. Each part is a [slice](/docs/templates/syntax/#expressions) of the text.

```text wrap
{{ issued | date_add(valid_months, "months") | date("%d %B %Y") }}
```

The data holds the day of issue and how many months the voucher lasts. [`date_add`](/docs/templates/calculations/#dates) works out the last day, and `date` prints it.

```text wrap
{{ redeem_url | barcode("qr", size=62, color="#1F4D3A", alt="Redeem this voucher online") }}
```

A [QR code](/docs/templates/rich-content/#barcode) of the address that redeems the voucher, in the green of the page border, with [alt text](/docs/templates/rich-content/#alt-text) for a screen reader.

## Make it yours

- Change the fonts in Word to your own, and put their TTF or OTF files in the ZIP. Include the bold and italic files the document uses, or those styles are drawn by slanting or thickening the regular one.
- Check the licence of a font before you send it to a service. The Open Font License and most commercial desktop licences allow embedding in a PDF, and some don't.
- A request with a library is converted by a worker that has those fonts and is kept warm for the next one, so the first request waits a little longer than the rest. [Send a font library](/docs/guides/fonts/#send-a-font-library) has the details and the limits.
- When every document uses the same fonts, [upload them once](/docs/guides/fonts/#upload-a-zip) or mount them, and leave `fontLibrary` out.
