# Font stand-ins: assessment of the SmartCollect suggestion

> HTML is laid out by Fagus, which gets stand-ins as the renamed copies of F2, handed to it as font data. The analysis below was written for the HTML engine of the time and its font library, fontique, and is kept as the record of why.

An assessment of "rusticdoc feature suggestion: control over font stand-ins" (SmartCollect, 2026-11-26, after moving 37 servers to 0.3.1). It checks each claim against the code and the stock `ghcr.io/crafted-systems/rusticdoc:0.3.1` image, scores it, and picks a solution.

## What was built

| # | Status | Where it differs from the plan below |
|---|---|---|
| F1 | Built: `RUSTICDOC_FONT_RULES_DIR` (`/font-rules` in the image), read by LibreOffice workers, HTML render workers and validation, and part of the reload signature. Reload returns `ignored_rules` and logs them, and startup logs them too | None |
| F2 | Built, on by default | No engine change was needed. The service gives Fagus a copy of each stand-in face with its `name` table rewritten to the missing family (`crates/core/src/sfnt.rs`), as font data. Only families the page or its stylesheets name are copied, found in one pass. There is no `RUSTICDOC_HTML_FONT_ALIASES` switch |
| F3 | Built as same-style stand-ins in `deploy/fonts-class.conf` (`101-rusticdoc-class.conf` in the image) | Calibri Light goes to Carlito and Arial Narrow and Microsoft Sans Serif to Liberation Sans, which are closer than Noto Sans. Arial MT is a metric alias to Liberation Sans. Segoe UI and the CJK aliases moved to the same-style file, because none of them keep widths, so validation now lists them in `missing_fonts`. The LibreOffice default-font spike was not done |
| F4 | Built: `font_substitutes` in the validation result, warnings that name the stand-in, rules reloaded with the catalog | The fallback differs by application, measured in the image: Word follows its font table (`swiss` gives Noto Sans, else Noto Serif), Calc follows each Excel font's `family` the other way round (`1`, serif, gives Noto Serif, else Noto Sans), and Impress gives Noto Sans whatever the file says. OpenDocument fallbacks weren't measured, so `drawn_with` is absent for them |
| F5 | Not built | Optional, as recommended |

## Scores

Each claim gets two scores out of 5:

- **Accuracy**: whether it is true as stated.
- **Weight**: how much it matters to operators who aren't SmartCollect.

Each proposed feature gets a verdict and a priority.

| # | Claim | Accuracy | Weight | Verdict |
|---|---|---|---|---|
| R1 | A missing font changes the face, and nobody is told how | 4 | 4 | True, but the cause is narrower than stated, and "nobody is told" overstates it |
| R2 | The two engines disagree about the same font | 5 | 4 | True exactly as stated, and it affects more names than the report lists |
| R3 | There is no supported way to add a stand-in, and the workaround fails silently | 5 | 4 | True. Both traps are real |
| R4 | Validation cannot see operator stand-ins and doesn't say what will be drawn | 5 | 3 | True, reproduced |

| # | Feature | Verdict | Priority | Size |
|---|---|---|---|---|
| F1 | A mounted directory of stand-in rules, included in reload | Do it as proposed, plus a warning for ignored files | 1 | Small |
| F2 | The HTML engine follows the same stand-ins | Do it, but alias fonts in the font collection instead of rewriting HTML | 2 | Medium |
| F3 | One fallback font for anything unmapped | Don't build it as proposed: it doesn't reach LibreOffice. Ship more stock aliases instead | 3 | Small |
| F4 | Validation counts operator stand-ins and says what each font is drawn with | Do it | 2 | Small to medium |
| F5 | Force a reload | Optional. F1 removes most of the need, and the rate limit already exists | 5 | Small |

## How this was checked

- **Code:** the missing-font report (`crates/core/src/fonts.rs`), the reload route (`crates/server/src/routes/fonts.rs`), the generated fontconfig files for LibreOffice workers (`crates/core/src/convert/worker.rs`) and HTML render workers (`crates/core/src/render.rs`), and the HTML engine of the time with fontique 0.6, the font library it used.
- **Image:** the stock 0.3.1 image was run locally. One-line DOCX and HTML files were sent to `POST /v1/convert`, and the face actually used was read from the `x-fonts-used` header. Operator rules were mounted into `/etc/fonts/conf.d` early (`05-`) and late (`99-`), and `POST /v1/templates/validate` was run against a mapped font.

## R1. A missing font changes how a letter looks

**Accuracy 4, weight 4.**

The table is right for the documents it describes, but the cause is narrower than "a missing font draws in Noto Serif". LibreOffice reads the hint that a Word file's font table (`word/fontTable.xml`) gives for each font, `<w:family w:val="swiss|roman|modern|script|auto"/>`, and that hint decides the fallback:

| Font | Font-table hint | Drawn with on 0.3.1 |
|---|---|---|
| Maven Pro, Trebuchet MS, Comic Sans MS, Aptos | none, or `auto` | Noto Serif |
| Maven Pro, Trebuchet MS, Comic Sans MS, Aptos | `swiss` | **Noto Sans** |
| Consolas | `modern`, fixed pitch | Noto Serif, even though it's marked monospace |
| Bookman Old Style | `roman` | Noto Serif |
| Calibri, Arial, Times New Roman, Cambria, Helvetica | any | Carlito, Liberation Sans, Liberation Serif, Caladea, Liberation Sans |

This explains the one row that looked odd in the report: Word writes `swiss` for Aptos, so Aptos lands in Noto Sans while the others land in Noto Serif. The SmartCollect templates that went serif probably have no hint for those fonts, which is common in templates made or edited by other tools. Monospace is worse than the report says: even a correct `modern` hint doesn't get a monospace face.

fontconfig alone would answer Noto Sans for every unknown name (`fc-match "Maven Pro"` gives Noto Sans). The serif choice is LibreOffice's own substitution, made after fontconfig answers. This matters for F3.

"Nobody is told" is too strong. Validation already lists unmapped fonts in `missing_fonts` with a warning, and every PDF response carries `x-fonts-used`. What is missing is any statement, before rendering, of what the font becomes. That is R4.

The claim about the previous engine bundling Aptos and the Microsoft core fonts wasn't checked, but it is plausible, and it is a real migration hazard.

## R2. The two engines disagree

**Accuracy 5, weight 4.**

Reproduced exactly:

| `font-family` | Word engine | HTML engine |
|---|---|---|
| `'Times New Roman'` | Liberation Serif | Noto Sans |
| `Arial`, `Helvetica` | Liberation Sans | Noto Sans |
| `Calibri` | Carlito | Noto Sans |
| `'Maven Pro'`, `Consolas` | Noto Serif (no hint) | Noto Sans |
| `serif`, `monospace`, `sans-serif` | n/a | Noto Serif, DejaVu Sans Mono, Noto Sans |
| `'Times New Roman', 'Liberation Serif'` | n/a | Liberation Serif |

The cause is confirmed in code. fontique, the font library under the HTML engine of the time, asks fontconfig only to resolve the generic families (`serif`, `sans-serif` and so on, in `backend/fontconfig.rs`). It looks up named families by name in its own table and never applies fontconfig's `<alias>` rules. So every alias in `deploy/fonts.conf`, the CJK ones included, does nothing for HTML.

The suggestion calls this cheap to fix by adding stand-ins to each `font-family` list. Adding them is not cheap to do correctly. See F2.

## R3. There is no supported way to add a stand-in

**Accuracy 5, weight 4.**

- **No documented route.** The fonts guide offers upload, mount and per-request fonts, and nothing to map one font to another.
- **Reload ignores rule changes.** `reload` compares a signature of `RUSTICDOC_FONTS_DIR` and the store's font cache, and nothing else. After the first call, a changed rule file gives `changed: false`, and no worker restarts.
- **A single-file mount goes stale.** A bind mount pins the file's inode. A deploy tool that writes a new file and renames it over the old one (Ansible's `template`, `cp` to a temp file and then `mv`) leaves the container reading the old inode. Writing in place keeps the inode. This is standard Linux bind-mount behaviour. It wasn't retested here, because Docker on macOS shares files differently.
- **The image's own rules live in `/etc/fonts/conf.d/100-rusticdoc.conf`.** An operator file mounted under that name would silently replace every stock alias.
- **No directory workaround today.** fontconfig's per-user directory (`~/.config/fontconfig/conf.d`) is out, because workers run with `HOME` set to a temporary directory.

**Stopgap SmartCollect can use now, with no code change:** update the rule file in place (`cat new.conf > mounted.conf`, not a rename), then touch any file under `/fonts` before calling reload. The signature changes, idle workers restart, and they read the new rules. That removes the container restart until F1 ships.

## R4. Validation cannot see operator stand-ins

**Accuracy 5, weight 3.**

Confirmed in code. `fonts::aliases()` parses `deploy/fonts.conf`, which is compiled in with `include_str!`, plus the system's `30-metric-aliases.conf`. It keeps the result in a `OnceLock` for the life of the process. Reproduced: with `Aptos → Carlito` mounted, conversion drew Carlito and validation still returned `"missing_fonts": ["Aptos"]`.

Two further limits:

- The parser reads only `<alias>` elements. An operator rule written as `<match>` would never be counted.
- Validation reads only Office formats, so HTML templates get no font report at all.

## F1. A mounted directory of stand-in rules

**Do it. Priority 1, small.**

- **New setting:** `RUSTICDOC_FONT_RULES_DIR`, unset by default. The image could declare `/font-rules` as a volume beside `/fonts`.
- **Workers read it.** Add `<include ignore_missing="yes">DIR</include>` after the system configuration in both generated files: `write_fontconfig` in `convert/worker.rs` and `with_font_dirs` in `render.rs`. `write_fontconfig` currently writes no file when there are no font directories, so it has to write one whenever the rules directory is set.
- **Late is fine for aliases.** A rules directory read after the system configuration worked in the test (Consolas mapped to Liberation Mono). An `<accept>` rule inserts the stand-in directly after the named family, so it still comes ahead of the generic fallbacks. An operator rule also comes ahead of a stock alias for the same name (for example `Calibri → X` before Carlito), which is what an operator would expect.
- **Reload sees it.** Add `directory_signature(rules_dir)` to the reload signature.
- **No silent traps.** fontconfig loads only files in an included directory whose names start with a digit and end in `.conf`. In the test, `stand-ins.conf` was ignored and `10-mono.conf` was read. Reload and startup should list ignored files in the response and the log, for example as `ignored_rules: ["stand-ins.conf"]`.
- **Docs.** Use `<accept>`, not `<prefer>`, so an uploaded real font wins. Mount a directory, never a single file.

## F2. The HTML engine follows the same stand-ins

**Do it, by a different route. Priority 2, medium.**

Rewriting `font-family` lists would have to cover:

- `<style>` blocks, `style` attributes, CSS assets and library stylesheets;
- the `font` shorthand (`font: 12pt Arial`), which the suggestion doesn't mention;
- `font-family` attributes on inline SVG;
- CSS escapes and comments, with a real tokenizer instead of a regex, in linear time.

All of that means editing documents sent by clients.

**Better: alias at the font collection.** fontique already supports this. `Collection::register_fonts(blob, Some(FontInfoOverride { family_name: Some("Times New Roman"), .. }))` registers Liberation Serif's files under the name Times New Roman, and keeps each file's weight and style. Before a render, for each alias whose source family isn't loaded and whose target is, the service registers the target's files under the source name. Nothing in the HTML changes, and the shorthand, SVG and every stylesheet are covered with no parsing.

- **What it needs:** the HTML engine of the time called `register_fonts(blob, None)` in its Blitz adapter. That needs a small API there, such as `AssetBundle::add_font_bytes_as(family, bytes)`. Send it upstream, and carry a `[patch]` fork until it lands.
- **Cost bound:** register only aliases whose source name appears anywhere in the page or its stylesheets. A substring check is linear, and a false positive only costs one extra registration. Render workers start fresh for each job, so nothing leaks between requests.
- **Single source of truth:** the same parsed alias set as F4, from the image's rules plus the operator's, so the two engines can't drift apart again.
- **Rollout:** this changes output: pages naming Times New Roman, Arial, Calibri or a CJK font switch fonts. rusticdoc is before 1.0 and the current behaviour is a bug, so turn it on by default, with a changelog entry and `RUSTICDOC_HTML_FONT_ALIASES=off` as the escape hatch for one release.
- **Fallback:** if upstream refuses and a fork is unwanted, rewrite with a tokenizer, using the `cssparser` crate that Stylo already uses, covering everything listed above.

## F3. One fallback font for anything unmapped

**Not as proposed. Priority 3, small, with a different shape.**

The design note says a catch-all fontconfig rule, read before the system rules, gave unknown fonts the fallback. That did not reproduce. The test rule appended `DejaVu Sans` with `binding="same"`, mounted early (`05-`) or late (`99-`):

| | Early (`05-`) | Late (`99-`) |
|---|---|---|
| Word engine, Maven Pro | Noto Serif, unchanged | Noto Serif, unchanged |
| HTML engine, Maven Pro | DejaVu Sans | Noto Sans |
| HTML engine, `serif` / `monospace` | unchanged | unchanged |

LibreOffice ignores the rule. It makes its own substitution after fontconfig answers, and that is the same reason fontconfig's stock Noto Sans answer turns into Noto Serif. Read early, the rule also changed the HTML engine's default sans-serif face for every page. SmartCollect may have used a rule of a different shape, so ask for their file before ruling the idea out. As specified, though, a fontconfig catch-all can't deliver "one answer for unknown fonts" in the Word engine.

What gets most of the value:

1. **More stock aliases in `deploy/fonts.conf`, chosen by category.** This needs no setting and helps every operator. These are class stand-ins, not metric-compatible ones:

   | Names | Stand-in |
   |---|---|
   | Aptos, Aptos Display, Trebuchet MS, Calibri Light, Arial MT, Arial Narrow, Microsoft Sans Serif, Tahoma, Verdana | Noto Sans |
   | Consolas, Lucida Console | Liberation Mono |
   | Book Antiqua, Palatino Linotype, Bookman Old Style, Century Schoolbook, Georgia, Garamond | Noto Serif |

   For Arial MT, check whether it is really just Arial under another name. If so it maps to Liberation Sans, which keeps the metrics.

2. **Mark class-only aliases.** For example, put them in a second file, `101-rusticdoc-class.conf`. That way validation keeps reporting those fonts as missing for layout while saying what they're drawn with, which is the suggestion's own point that a fallback isn't a layout stand-in.

3. **Explore LibreOffice's own default fonts** before promising a catch-all setting. The VCL `DefaultFonts` configuration could be written into the seeded worker profile. That is the layer that actually picks Noto Serif.

4. **Document the font-table hint.** A Word template whose font table marks a font as `swiss` already falls back to sans-serif.

## F4. Validation counts operator stand-ins and says what each font is drawn with

**Do it. Priority 2, small to medium.**

- **Reload the alias set.** Parse the operator rules directory with the same parser as `deploy/fonts.conf`. Replace the `OnceLock` with state that reload refreshes.
- **Keep `missing_fonts` as it is**, meaning fonts with no metric-compatible stand-in, so existing clients see no change. Fonts on a class-only alias stay in it.
- **Add a field:** `font_substitutes: [{ "family": "Aptos", "drawn_with": "Carlito", "metric_compatible": false, "source": "operator" }]`. The `source` is `image`, `operator` or `fallback`.
- **Unaliased fonts in the Word engine:** predict the fallback from the font-table hint that `fonts::referenced` can read from the same part: `swiss` gives Noto Sans, anything else Noto Serif. Pin that prediction with an integration test against the image, so a LibreOffice upgrade that changes it fails CI instead of drifting quietly.
- **Rule shape:** document that only `<alias>` rules are modelled. `<match>` rules apply to rendering but don't appear in the report.
- **Later:** extend the report to HTML templates by reading `font-family` names, which is the same scan F2 needs.

SmartCollect's per-server measurement ("render a sample per font and read the PDF") can already use the `x-fonts-used` header instead of parsing the PDF. That is worth telling them now.

## F5. Force a reload

**Optional. Priority 5, small.**

The suggestion asks for a limit and an audit line. Both exist already: reload acts at most once every 10 seconds, and logs `fonts reload` with `changed`. Anyone can already call it when no API key is set. Once F1 puts the rules directory in the signature, the remaining case is a change the service can't see, such as a rule file edited in place without its mtime changing, which is rare. If it is added, use `POST /v1/fonts/reload?force=true` under the same 10-second limit, with `forced` in the log line. A one-minute limit isn't needed: a forced reload restarts only idle workers, the same as an ordinary changed reload.

## Notes on the design notes

| Note | Holds? |
|---|---|
| Directory, not file. Only `[0-9]*.conf` files are read | Yes, verified |
| Use `<accept>` so an uploaded real font wins | Yes. The stock `fonts.conf` already does |
| A catch-all read before the system rules behaves | Not reproduced in the Word engine, and it changed the HTML engine's sans-serif default |
| A fallback isn't a layout stand-in, so keep counting it as missing | Yes |
| Rewriting HTML needs bounds and linear time | Yes if rewriting, but F2's collection alias avoids rewriting. The list also missed the `font` shorthand and SVG |
| A forced reload needs a limit and an audit line | Both exist already: 10 seconds and the `fonts reload` log line |

## Suggested order

1. F1 and F4 together. They share the alias parser and the reload hook. Ship them with the docs fix for single-file mounts and file names.
2. The stock class aliases from F3, in the same release, with a changelog entry, since they change output for those names.
3. F2: the upstream engine change first, then the collection alias, on by default.
4. The LibreOffice default-font spike, and F5 only if someone still needs it.
