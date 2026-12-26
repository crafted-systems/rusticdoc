# Fonts

<!-- Generated from site/src/content/docs/docs/guides/fonts.md by site/scripts/generate-skills.mjs. Do not edit. -->

Add fonts by uploading them, mounting them or sending them with a request, choose what stands in for a font the service lacks, and check which fonts a document used.

> **rusticdoc Cloud**
>
> In rusticdoc Cloud you upload a font once and every render of your organisation has it, with no volume to mount and no reload. An organisation's fonts are shared by its test and live environments, so only a live key may upload or delete one. Uploading needs the Starter plan or above, and each plan limits how many fonts you keep. See [plans, limits and usage](https://rusticdoc.com/docs/cloud/limits/).

When a document names a font the service doesn't have, another font stands in for it and you get no error. Its line and page breaks can move. Word's default font, Aptos, isn't in the image, so a document set in it comes out in Noto Sans unless you add Aptos or [choose a stand-in](#map-a-font-to-a-stand-in) for it.

There are four ways to add a font, and none of them needs a rebuild.

| Way | Needs | Applies to | Survives a restart |
|---|---|---|---|
| Upload to the store | `RUSTICDOC_STORE` | Every caller and replica | Yes |
| Mount at `/fonts` | A volume, then a reload | This replica, for every caller | As long as the mount does |
| Send a [library](#send-a-font-library) with a request | Nothing | Requests that bring it | No |
| Send [`fonts`](#fonts-for-one-request) with a request | Nothing | That request | No |

## Upload a ZIP

`POST /v1/fonts` takes one file in the `file` field, either a ZIP of TTF, OTF or TTC files or one such file, and returns `201`.

```bash
curl -H "X-Api-Key: $KEY" -F file=@brand-fonts.zip \
  http://localhost:9027/v1/fonts -o uploaded.json
jq -e '.fonts[0].file == "font.ttf" and (.skipped | length) == 0' uploaded.json
curl -H "X-Api-Key: $KEY" -X DELETE \
  "http://localhost:9027/v1/fonts/$(jq -r '.fonts[0].id' uploaded.json)"
```

The response lists what was stored and what in the ZIP was left out:

```json
{
  "fonts": [
    {
      "id": "f1e899278b7b4491aba5b6a8253c4b04c050cc59b21865be5c37559a775153cd",
      "file": "font.ttf",
      "size": 81600,
      "faces": [{ "family": "Caladea", "style": "normal", "weight": 400 }],
      "uploadedAt": "2026-11-06T20:34:06Z"
    }
  ],
  "skipped": [{ "file": "LICENSE.txt", "reason": "not a font" }],
  "syncIntervalSeconds": 30
}
```

The `id` is the hex SHA-256 of the font file, so uploading the same font again changes nothing.

A file that has a font extension but isn't a readable font fails the whole upload with a `400`. Anything else in a ZIP, like a licence, is reported under `skipped`, and so are WOFF, WOFF2, EOT, PFB and PFA files, which aren't supported. A ZIP with no fonts in it gets a `400`, as does a form with more than one file.

The upload and each font can be at most 128 MB. A ZIP can expand to at most 256 MB and hold at most 2,000 entries.

The store holds at most `RUSTICDOC_MAX_STORED_FONTS` fonts (default `2000`) and `RUSTICDOC_MAX_FONT_STORAGE` bytes (default `1GB`), and an upload past either gets `403 quota_exceeded`. Without a store, you get `501 store_not_configured`.

## What reaches other replicas

| | This replica | Other replicas |
|---|---|---|
| Upload | In use when the request returns | Within `RUSTICDOC_STORE_SYNC_INTERVAL`, default `30s` |
| Delete | Gone when the request returns | Within the same interval |

LibreOffice needs fonts as files, so each replica copies the stored fonts to `RUSTICDOC_FONT_CACHE_DIR` and rebuilds that copy when it starts. `/ready` returns `503` until a new replica has its copy, so point your readiness probe at it (see [running many containers](https://rusticdoc.com/docs/operate/many-containers/)).

A mounted font reaches only the replicas that mount it and call reload, and fonts sent with a request reach nothing else.

## Mount and reload

Mount fonts at `/fonts`, or wherever `RUSTICDOC_FONTS_DIR` points, then ask the service to reload:

```bash
curl -X POST -H "X-Api-Key: $KEY" http://localhost:9027/v1/fonts/reload
```

```json
{ "families": 218, "faces": 346, "changed": true, "ignored_rules": [] }
```

`changed` is `false` when neither the font directories nor the [stand-in rules](#map-a-font-to-a-stand-in) have changed, and then no LibreOffice worker restarts. Otherwise idle workers restart on the new set, and busy ones finish their current job first. `ignored_rules` lists any file in the rules directory that fontconfig skips.

The route acts at most once every 10 seconds. A second call inside that gets `429 too_many_requests`, so retry after a few seconds. With a store, it also syncs stored fonts on this replica.

## Map a font to a stand-in

When you can't add a font, for its licence or because no one has it, you can say what draws it instead. Both engines follow the same rules: LibreOffice for Word, Excel and PowerPoint, and Fagus for HTML. Validation reads them too.

Put fontconfig rule files in a directory, mount it at `/font-rules`, or wherever `RUSTICDOC_FONT_RULES_DIR` points, and call reload. A change to the directory counts as a change, so workers restart on the new rules.

```xml
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <alias binding="same"><family>Aptos</family><accept><family>Carlito</family></accept></alias>
  <alias binding="same"><family>Maven Pro</family><accept><family>Noto Sans</family></accept></alias>
</fontconfig>
```

- **Name files with a leading digit and `.conf`, like `10-stand-ins.conf`.** fontconfig reads nothing else in the directory. A file named `stand-ins.conf` is skipped, and reload names it under `ignored_rules`.
- **Use `<accept>`, not `<prefer>`.** An accepted stand-in comes after the font it replaces, so the real font wins as soon as someone uploads or mounts it. Your rules come ahead of the image's, so `Calibri` to something else beats the image's Carlito.
- **Mount the directory, not a single file.** A container keeps reading the file it started with when a deploy replaces a single-file mount, so the change is never seen. A Kubernetes ConfigMap mounted as a directory works.

Validation counts a font with one of your stand-ins as served, so it leaves `missing_fonts`, and reports the stand-in under `font_substitutes` with `"source": "operator"`.

## Stand-ins in the image

The image maps the Microsoft fonts that have free fonts with the same widths, so documents that name them keep their line and page breaks:

| A document names | It gets |
|---|---|
| Arial, Arial MT, Helvetica | Liberation Sans |
| Times New Roman | Liberation Serif |
| Courier New | Liberation Mono |
| Calibri | Carlito |
| Cambria | Caladea |

Other common fonts get a stand-in of the same style, so a sans-serif letter stays sans-serif. These don't share the original's widths, so validation still lists them in `missing_fonts`, naming the stand-in:

| A document names | It gets |
|---|---|
| Calibri Light | Carlito |
| Arial Narrow, Microsoft Sans Serif | Liberation Sans |
| Aptos, Aptos Display, Aptos Narrow, Trebuchet MS, Tahoma, Verdana, Segoe UI, Century Gothic, Franklin Gothic Book, Gill Sans MT, Lucida Sans, Corbel, Candara | Noto Sans |
| Consolas, Lucida Console, Cascadia Code, Cascadia Mono | Liberation Mono |
| Georgia, Garamond, Book Antiqua, Palatino Linotype, Bookman Old Style, Century Schoolbook, Constantia | Noto Serif |

A font with no rule at all falls back to the engine's own choice:

| Document | Falls back to |
|---|---|
| Word | Noto Sans if the file's font table marks the font sans-serif (`swiss`), otherwise Noto Serif, monospace included |
| Excel | Noto Serif if the file marks the font serif, otherwise Noto Sans |
| PowerPoint | Noto Sans |
| HTML | Noto Sans |

Word marks the fonts it knows, but templates made or edited by other tools often don't, and then a sans-serif font comes out serif. A [stand-in rule](#map-a-font-to-a-stand-in) settles it.

## Send a font library

A request can bring the fonts its document is set in, as a ZIP in `fontLibrary`. No other request sees them, so one service can render for several customers who each have their own brand fonts, and it needs no store to do it.

```bash
curl -F files=@report.docx -F fontLibrary=@brand-fonts.zip \
  http://localhost:9027/v1/convert -o report.pdf
head -c4 report.pdf | grep -q %PDF
```

`/v1/render`, `/v1/render/batch`, `/v1/convert`, `/v1/templates/validate` and the template previews take it, and a request can send an [asset library](assets.md#send-a-library) with it. The ZIP follows the rules of an [upload](#upload-a-zip): TTF, OTF and TTC files, in any folder. A file with one of those extensions that isn't a font fails the request with a `400`, and anything else, like a licence or a WOFF file, is left out. It can hold at most 200 fonts of up to 128 MB each, and the request has to fit `RUSTICDOC_BODY_LIMIT`.

To save sending the same ZIP again, send `fontLibraryHash`, the hex SHA-256 of one this caller sent recently, in its place. This works in a JSON body too.

```bash
curl -F files=@report.docx -F fontLibrary=@brand-fonts.zip \
  http://localhost:9027/v1/convert -o first.pdf
curl -F files=@report.docx \
  -F "fontLibraryHash=$(openssl dgst -sha256 -r brand-fonts.zip | cut -d' ' -f1)" \
  http://localhost:9027/v1/convert -o second.pdf
head -c4 second.pdf | grep -q %PDF
```

On a miss you get `404 font_library_not_cached` and send the ZIP. A hit is never guaranteed, because each replica remembers only what it was sent, and forgets it on a restart or when it needs the room.

Behind a proxy that serves several customers with one API key, send [`X-Library-Scope`](assets.md#keep-libraries-apart-behind-a-proxy) to keep each customer's libraries apart.

Each engine uses the library this way:

- **LibreOffice** converts on a worker started with the library's fonts. The worker is kept warm for the next request that brings the same library, and never takes any other job. The first request with a library waits for its worker to start, and the ones after it don't. At most half of `RUSTICDOC_WORKERS`, and at least one, are kept with libraries, and one that waits two minutes without a job gives its place to a plain worker. Your [stand-in rules](#map-a-font-to-a-stand-in) still apply.
- **Fagus** draws a family the library holds when an HTML page or its stylesheets name it, as in `font-family: "Brand Sans"`.
- **Validation** counts the library's fonts as loaded. A font the template names that the library holds is in neither `missing_fonts` nor `font_substitutes`, and gets no warning.

Libraries are unpacked to the temp directory, where all of them together take at most `RUSTICDOC_MAX_FONT_LIBRARY_SPACE`, 512 MB by default. The ones nothing uses are removed to make room, the one used longest ago first. A library a warm worker holds is in use. A library that takes more than the limit gets a `400`, and one that finds the room taken by others in use gets `503 busy`.

A request can't send both `fonts` and `fontLibrary`, and gets a `400` if it does. Put the fonts in the library.

A library adds to the image's, mounted and stored fonts and doesn't hide them. Customers who mustn't use each other's fonts should send them only in libraries, and give them family names the service doesn't already have.

## Fonts for one request

Send `fonts` files with a [`/v1/render`](pipeline.md) or [`/v1/convert`](convert.md) request and they apply to that conversion alone.

```bash
curl -F files=@report.docx -F fonts=@font.ttf \
  http://localhost:9027/v1/convert -o report.pdf
head -c4 report.pdf | grep -q %PDF
```

A request can send at most 8 fonts of up to 32 MB each, as raw TTF, OTF or TTC files and not as a ZIP. The job runs on a worker of its own that's discarded afterwards, which makes it slower. One example took about 1.4 seconds instead of about 100 ms, so keep this in mind if your `RUSTICDOC_API_TIMEOUT` is short. A [font library](#send-a-font-library) keeps its worker warm, and validation reads it too.

## List

`GET /v1/fonts` lists every face available, whether it comes from the image, the mount or the store. It takes any valid credential.

```bash
curl http://localhost:9027/v1/fonts -o fonts.json
jq -e 'map(.family) | index("Caladea") != null' fonts.json
```

| Field | Meaning |
|---|---|
| `family`, `style`, `weight` | The face, like `Caladea`, `normal`, `400` |
| `file` | The file's name, without a path |
| `mounted` | `true` when it came from the mounted directory |
| `id` | Only on stored fonts. The id to delete it by |

## Delete

`DELETE /v1/fonts/{id}` removes a stored font and returns `204`, or `404` for an unknown id. Documents that name the font then fall back to another one, with no error.

A font from the image or a mount has no `id`, so you can't delete it this way.

## Who can change fonts

Anyone with the [API key](authentication.md) can upload and delete fonts. With no key configured, anyone who can reach the service can. A font decides what the digits look like in every document, and every service on the same store uses the same fonts.

## Chinese, Japanese and Korean fonts

The image has Noto Sans CJK but not Noto Serif CJK, which would add 53 MB. Windows CJK font names map to the Noto variant for their script, so Simplified Chinese never takes the Hong Kong forms:

| A document names | It gets | With Noto Serif CJK added |
|---|---|---|
| SimSun, NSimSun, FangSong, KaiTi | Noto Sans CJK SC | Noto Serif CJK SC |
| PMingLiU, MingLiU | Noto Sans CJK TC | Noto Serif CJK TC |
| MS Mincho, MS PMincho, Yu Mincho | Noto Sans CJK JP | Noto Serif CJK JP |
| Batang, BatangChe, Gungsuh | Noto Sans CJK KR | Noto Serif CJK KR |
| SimHei, Microsoft YaHei, Microsoft JhengHei, MS Gothic, Meiryo, Malgun Gothic, Gulim, Dotum | The Noto Sans CJK variant for its script | No change |

The names match in their own scripts too, like 宋体 and ＭＳ 明朝, in Office documents and HTML pages alike. None of these keep the original's line breaks, because no free font matches their widths, so validation lists them in `missing_fonts`.

To get the serif faces back, add `NotoSerifCJK-Regular.ttc` and `NotoSerifCJK-Bold.ttc` in any of the three ways above. They're under the SIL Open Font License, from the [Noto CJK releases](https://github.com/notofonts/noto-cjk/releases) or Debian's `fonts-noto-cjk`. Each is about 27 MB, under the 128 MB limit for one font. Nothing else needs to change, because the serif names above ask for Noto Serif CJK first.

## Find fonts a template needs

[Validation](https://rusticdoc.com/docs/templates/validate/) reports the fonts that a DOCX, XLSX, PPTX, ODT, ODS or ODP template names but the service hasn't loaded, and what draws each one instead:

```bash
curl -F template=@letter.docx \
  http://localhost:9027/v1/templates/validate | jq '{missing_fonts, font_substitutes}'
```

```json
{
  "missing_fonts": ["Aptos"],
  "font_substitutes": [
    { "family": "Aptos", "drawn_with": "Noto Sans", "metric_compatible": false, "source": "image" },
    { "family": "Calibri", "drawn_with": "Carlito", "metric_compatible": true, "source": "image" }
  ]
}
```

| Field | Meaning |
|---|---|
| `family` | The font the template names |
| `drawn_with` | The font that draws it. Absent when that isn't known: outside the image, and for a fallback in OpenDocument files |
| `metric_compatible` | `true` when the stand-in has the same widths, so line breaks hold |
| `source` | `image` or `operator` for a stand-in in those rules, `fallback` when no rule names one |

`missing_fonts` lists the fonts whose text can move: those on a fallback or on one of the image's same-style stand-ins. A font with a same-width stand-in, like Calibri, isn't in it, and neither is one you [mapped yourself](#map-a-font-to-a-stand-in). Each missing font also gets a warning that names what draws it. The rules are the same files a conversion uses, so the report agrees with the PDF. To keep the line breaks, upload or mount the font.

A font in the request's [font library](#send-a-font-library) counts as loaded, like an uploaded or mounted one: it's in neither `missing_fonts` nor `font_substitutes`, and gets no warning. `source` keeps its values.

The warning ends by saying where to add the font: `/v1/fonts` or the fonts directory when the service has a store, and the fonts directory alone when it doesn't. If callers reach rusticdoc through a service of your own, they can reach neither, so set `RUSTICDOC_MISSING_FONT_ADVICE` to a sentence of your own, like `Add it on the Fonts screen`, or to `none` to end the warning at what moves.

Validation reads the fonts named by the document's text, styles and theme. A font used only in an embedded object or a chart isn't checked.

## Check what a document used

A PDF response has an `x-fonts-used` header that lists the fonts named in that PDF.

```bash
curl -F template=@report.docx -F steps=convert \
  http://localhost:9027/v1/render -D headers.txt -o report.pdf
grep -qi "^x-fonts-used: .*Carlito" headers.txt
```

A conversion doesn't fail or warn when a template names a font the service lacks, so compare this header against the font you expected, or validate the template first. If a font fell back, the fallback's name is what appears here. The header is absent on results that aren't PDFs, on PDFs over 32 MB, and when no names were found.
