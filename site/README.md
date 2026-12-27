# rusticdoc.com

The marketing site and documentation, built with [Astro](https://astro.build) and [Starlight](https://starlight.astro.build). The output in `dist/` is static.

```bash
npm ci
npm run dev        # http://localhost:4327
npm run build
```

## Where things live

| Path | Holds |
|---|---|
| `src/pages/` | Marketing pages; `[lang]/` builds the translated ones |
| `src/views/` | The home, About, Cloud, Pricing, Open source and 404 pages, drawn in any language, and `Legal.astro` for the policies |
| `src/locales/` | The words of the marketing pages, one file per language |
| `src/content/docs/docs/` | Documentation, served under `/docs/`. `cloud/` and `mcp.md` cover rusticdoc Cloud |
| `src/content/legal/` | rusticdoc Cloud's Terms, Privacy Policy and Refund Policy, served at `/terms/`, `/privacy/` and `/refunds/` in English only. The dashboard links here |
| `src/content/docs/docs/reference/` | `api/` and `cli.md` are generated, so do not edit them |
| `src/site.ts` | The version and image name the marketing pages use, and the cloud's addresses. `PUBLIC_CLOUD_APP_URL` points sign-in and sign-up at another dashboard, such as staging |
| `src/plans.ts` | The cloud's plans, as the cloud defines them. Change both together |
| `src/components/SignupSource.astro` | On every page: notes the website a visitor came from and adds it to the links to the dashboard, so a sign-up is counted to its channel. The Privacy Policy describes it, so change both together |
| `samples/` | The invoice shown across the site, and how to rebuild it |
| `samples/gallery/` | The scripts that write the template gallery's Word and Excel files, render every template and check what they cover. See [the template gallery](#the-template-gallery) |
| `public/samples/gallery/` | The gallery's templates, data, partials, fonts, assets and results, as visitors download them |
| `src/assets/gallery/` | The picture of each gallery template's first page |
| `src/content/docs/docs/gallery/` | The gallery's pages: `index.mdx` and one page per template |

## Languages

The home page, About, Cloud, Pricing, Open source, the 404 page and the menus and footer around them are in English, French, German and Spanish. English is at the root (`/`, `/about/`), and each other language has the same pages under its code (`/fr/`, `/fr/about/`). The docs and the blog are in English only.

- Every word on those pages comes from `src/locales/<code>.json`. English is the source; the others have the same keys. `npm run check:words` fails on a missing key, or a `{placeholder}` or tag that differs from the English.
- New text goes in all five files. Write it in English first, then translate it in the same change. Keep code, names and formats as they are.
- Links to the translated pages go through `localize()` in `src/i18n.ts`, so a French page links to French pages and to the English docs.
- The language menu sits in the top bar beside the theme switch. A choice is kept in this browser, and the English home and About pages then take the reader to their language. Search engines find each version through `hreflang` links and the sitemap.
- A new language needs a file in `src/locales/`, an entry in `LANGUAGES` in `src/i18n.ts`, and its code in `TRANSLATIONS` in `astro.config.mjs`, which puts its 404 page where the Worker looks.

## Writing docs

- Say only what the code does and what has been run. Anything unproven goes in `docs/project/known-limits.md`, not in a promise.
- Plain words, sentence case, active voice. No superlatives, and no comparisons that were not measured.
- Each page has `title`, a one-sentence `description` and `sidebar: { order: n }` in its frontmatter.
- Add `test` to the opening fence of a shell example, as in ` ```bash test `, and `npm run test:examples` runs it against a real service.

## Tested examples

`npm run test:examples` starts the image (`IMAGE`, default `rusticdoc:site`) on port 9027 with a file store and no credentials, and runs each `test` block in a new directory holding these files:

| File | What it is |
|---|---|
| `invoice.docx`, `invoice.json` | The sample template and its data |
| `letter.txt`, `letter.json` | `Dear {{ customer.name }},` and a total, and data for it |
| `report.docx`, `deck.pptx`, `sheet.xlsx` | Ordinary documents with no tags |
| `a.pdf`, `b.pdf` | One-page PDFs |
| `form.pdf` | A PDF with text fields `name` and `date` and a checkbox `agree` |
| `brand-fonts.zip`, `font.ttf` | A ZIP holding one TrueType font, and that font |
| `logo.png` | A small PNG |
| `receipt.docx`, `receipt.json`, `payslip.money.txt` and the rest | Every template, data file, partial, asset and font of the [template gallery](#the-template-gallery), under its own name. Results, such as the PDFs, are left out |

Blocks run under `bash -euo pipefail`, one block per shell, with `curl` set to fail on an HTTP error, so a block has to make its own state. `KEY` is set; the service ignores it because it has no credentials configured. Add `test=fail` to a block that must fail, to show an error response.

## The template gallery

`/docs/gallery/` lists nineteen templates. The invoice is the sample the rest of the site uses. The others are in `samples/gallery/` and `public/samples/gallery/`:

- **Word templates** are written by a Python module each, such as `receipt.py`, with `kit.py` holding what they share: the page, the styles, tables with fixed column widths, and custom document properties. The three e-invoices share `einvoice.py`.
- **The Excel template** is written by `timesheet.py`, with openpyxl.
- **HTML and XML templates** are written by hand and kept in `public/samples/gallery/`: `sales-report.html` with its stylesheet and pictures, `order-confirmation.html`, and the XML template of each e-invoice, `<name>.xml`.

A template's data is `public/samples/gallery/<name>.json`, a partial it imports is `<name>.<partial>.txt`, and a font library it needs is `<name>.fonts.zip`.

The fonts are unchanged files from the [Google Fonts repository](https://github.com/google/fonts) (`ofl/dmserifdisplay`, `ofl/titilliumweb`, `ofl/arvo`, `ofl/atkinsonhyperlegible`), all under the SIL Open Font License 1.1. Each family's licence text is kept with it: inside `gift-voucher.fonts.zip`, and as `Arvo-OFL.txt` and `AtkinsonHyperlegible-OFL.txt`. `order-confirmation-logo.png` was drawn by the service from an SVG and isn't rebuilt.

To change a template, edit its module, its file or its data, then rebuild everything with a service running:

```bash
python3 -m pip install python-docx openpyxl pymupdf
SERVICE=http://localhost:9027 samples/gallery/make-gallery.sh
```

Run it again after each release of the engine, with that release's image as the service, and look at what `git status` lists. It does five things:

1. Writes the `.docx` and `.xlsx` files. The same module always gives the same bytes.
2. Validates each of them against its data, and stops if one has a finding, a missing font or a substituted font. The templates use Liberation Sans and Liberation Serif, which the image carries. The gift voucher uses the fonts in its ZIP, which goes with its requests as `fontLibrary`.
3. Renders each template to what its page shows: a PDF for most, a Factur-X PDF, XML, a workbook or an email for the others. A result named `<name>.filled.<ext>` has the template's own extension.
4. Replaces a result, and the picture of its first page in `src/assets/gallery/`, only where it differs from the one kept: a page that looks different, or other text in the XML or the email. An unchanged template leaves no diff.
5. Checks with `coverage.py` that every part of the template language is in at least one template, and rewrites the table under "Find a template by what it uses" in `index.mdx`. A feature added to the engine goes in that script's `FEATURES` and in a template.

The e-invoices are checked too, when the tools are there. Start the service with the validator from `deploy/einvoice-validator` and `RUSTICDOC_EINVOICE_VALIDATOR_URL`, and the script stops at an invoice that fails EN 16931. Set `TOOLS_IMAGE` to an image with veraPDF, as `test/einvoice/check.sh` does, and it stops at a PDF that isn't PDF/A-3b:

```bash
TOOLS_IMAGE=gotenberg/integration-tools:latest \
  SERVICE=http://localhost:9027 samples/gallery/make-gallery.sh
```

Without them it prints which checks it left out. Run both before you commit a changed e-invoice.

The pages' own text is written by hand. When a template's tags change, change the tags quoted on its page too.

## Stale code block styles

Astro caches rendered docs in `.astro/` and `node_modules/.astro/`, including the address of the code block stylesheet. After changing `expressiveCode` in `astro.config.mjs`, delete both and rebuild, or code blocks lose their styling and `npm run check:links` reports the old stylesheet as missing.

## Social image

The demo at the top of the repository's README is `.github/assets/demo.gif`, and the same sixteen seconds are at `/demo.mp4` for posts. Both are drawn from `scripts/demo/demo.html` with the pages the engine makes from the sample invoice, so nothing in them is mocked. After the sample or a release changes how it looks, make them again from the repository root, with Docker, Chrome, Node.js 22, poppler and ffmpeg installed:

```sh
site/scripts/demo/demo.sh ghcr.io/crafted-systems/rusticdoc:0.10.3
```

`public/og.png` is rendered from `scripts/og.html`. After changing it, run this from `site/` with Chrome installed (the path is for macOS):

```bash
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --hide-scrollbars --allow-file-access-from-files --force-device-scale-factor=1 --window-size=1200,630 --screenshot="$PWD/public/og.png" "file://$PWD/scripts/og.html"
```

## Blog

Posts are Markdown files in `src/content/blog/`. A post's address is the year of its `date` and its file name: `introducing-rusticdoc.md` dated 2026 is `/blog/2026/introducing-rusticdoc/`, and `/blog/2026/` lists that year's posts. The frontmatter needs `title`, `description`, `date`, `cover` and `coverAlt`, and takes an `author`, which is otherwise the rusticdoc team, and a `tag`, the small label above the title such as Announcement. `draft: true` keeps a post out of the built site.

A post's cover is shown on its card, at the top of the post and as its share image. Each one is rendered from an HTML file in `scripts/blog-covers/`, at twice its 1200 by 630 size so it stays sharp. For `introducing-rusticdoc`, run this from `site/`:

```bash
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --hide-scrollbars --allow-file-access-from-files --force-device-scale-factor=2 --window-size=1200,630 --screenshot="$PWD/src/assets/blog/introducing-rusticdoc.png" "file://$PWD/scripts/blog-covers/introducing-rusticdoc.html"
```

A post with pictures of its own keeps their sources in a folder beside its cover. `scripts/blog-covers/why-we-created-rusticdoc/` holds that post's cover, its four pictures and the stylesheet they share. `sh scripts/blog-covers/why-we-created-rusticdoc/render.sh` renders all five.
