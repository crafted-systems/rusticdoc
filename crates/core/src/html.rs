//! HTML to PDF with Fagus, a layout engine with no browser and no network.
//!
//! Fagus parses the HTML and CSS, lays them out in pages as Chrome prints them
//! and writes the PDF itself. It runs no script and fetches nothing: an image,
//! stylesheet or font reaches it only as an asset, sent with the request and
//! named by its file name, or held by the service and named by the page. It
//! reads no other file, because no base directory is ever set. Fonts come from
//! the system's fontconfig, which in the image includes the mounted font
//! directory and the stored fonts, and from font assets.
//!
//! A service runs this in the render worker, under its memory and CPU limits,
//! because the layout of a hostile page is unbounded work.

use rusticdoc_template::assets::{self, AssetDirs, AssetKind as HeldKind};
use serde::{Deserialize, Serialize};

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, LazyLock};

use bytes::Bytes;
use regex::Regex;

use crate::error::{Error, Result};
use crate::fonts::{LibraryFont, StandIn};
use crate::job::Document;

/// Extensions sent to Fagus rather than LibreOffice.
pub const EXTENSIONS: &[&str] = &["html", "htm", "xhtml"];

/// Most assets one conversion may carry.
pub const MAX_ASSETS: usize = 200;

/// True for a document Fagus converts.
pub fn is_html(doc: &Document) -> bool {
    EXTENSIONS.contains(&doc.extension().as_str())
}

/// The engine that turns HTML into PDF.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HtmlEngine {
    /// Fagus: CSS layout with paged media, no network. `fulgur`, the engine
    /// before it, is read as this one.
    #[default]
    #[serde(alias = "fulgur")]
    Fagus,
    /// LibreOffice's Writer/Web import, for simple HTML.
    LibreOffice,
}

impl HtmlEngine {
    pub fn parse(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "fagus" | "fulgur" => Ok(Self::Fagus),
            "libreoffice" => Ok(Self::LibreOffice),
            other => Err(Error::InvalidRequest(format!(
                "'htmlEngine' is '{other}'; use 'fagus' or 'libreoffice'"
            ))),
        }
    }
}

/// How one page is laid out, beyond what its own CSS says.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HtmlOptions {
    /// Turn the default page to landscape. An `@page { size }` rule wins,
    /// unless `paper_size` is set, which is already turned.
    pub landscape: bool,
    /// The size of every page, over any `@page { size }` rule.
    #[serde(default)]
    pub paper_size: Option<crate::page::PaperSize>,
    /// The margins of every page, over any `@page { margin }` rule.
    #[serde(default)]
    pub margins: Option<crate::page::Margins>,
    /// Tagged PDF/UA-1, with bookmarks from the headings.
    pub pdfua: bool,
    /// Where the images and stylesheets the page names are found, when they
    /// were not sent with the request.
    #[serde(default)]
    pub library: AssetDirs,
    /// Fonts the service lacks and the faces that stand in for them, as
    /// LibreOffice would draw them. Fagus finds fonts by name alone, so each
    /// one the page names is given to it as a copy under the missing name.
    #[serde(default)]
    pub stand_ins: Vec<StandIn>,
    /// The fonts in the request's font library. Those whose families the page
    /// or its stylesheets name are given to Fagus, and stand in for nothing.
    #[serde(default)]
    pub library_fonts: Vec<LibraryFont>,
}

/// Most stand-in families given to one page, and most bytes of copies. A CJK
/// face is about 20 MB, so this covers a few of those within the render
/// worker's memory.
const MAX_STAND_INS: usize = 24;
const MAX_STAND_IN_BYTES: usize = 128 * 1024 * 1024;

/// What kind of asset a file is, by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AssetKind {
    Image,
    Css,
    Font,
}

fn kind_of(doc: &Document) -> Option<AssetKind> {
    match doc.extension().as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" => Some(AssetKind::Image),
        "css" => Some(AssetKind::Css),
        "ttf" | "otf" | "ttc" | "woff2" => Some(AssetKind::Font),
        _ => None,
    }
}

/// Refuses assets Fagus is not given, before any work: a typo in a file name
/// should not quietly drop a logo.
pub fn check_assets(assets: &[Document]) -> Result<()> {
    if assets.len() > MAX_ASSETS {
        return Err(Error::InvalidRequest(format!(
            "{} assets is more than the {MAX_ASSETS} one conversion may carry",
            assets.len()
        )));
    }
    for doc in assets {
        if kind_of(doc).is_none() {
            return Err(Error::InvalidRequest(format!(
                "asset '{}' is not an image (PNG, JPEG, GIF, SVG, WebP), a stylesheet (CSS) or a font (TTF, OTF, TTC, WOFF2)",
                doc.name
            )));
        }
    }
    Ok(())
}

/// The stylesheets a page links to, in order, by the name in `href`. A link in
/// a comment or only for screens is not one.
fn linked_stylesheets(html: &str) -> Vec<String> {
    static COMMENT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").expect("a valid pattern"));
    static LINK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?is)<link\s[^>]*>").expect("a valid pattern"));
    static ATTRIBUTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?is)\s(rel|href|media)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))"#)
            .expect("a valid pattern")
    });
    let html = COMMENT.replace_all(html, "");
    let mut found = Vec::new();
    for link in LINK.find_iter(&html) {
        let (mut sheet, mut href, mut screen) = (false, None, false);
        for attribute in ATTRIBUTE.captures_iter(link.as_str()) {
            let value = (2..=4)
                .find_map(|i| attribute.get(i))
                .map_or("", |m| m.as_str().trim());
            match attribute[1].to_ascii_lowercase().as_str() {
                "rel" => {
                    sheet = value
                        .split_ascii_whitespace()
                        .any(|v| v.eq_ignore_ascii_case("stylesheet"));
                }
                "href" => href = Some(value.strip_prefix("./").unwrap_or(value)),
                _ => screen = value.eq_ignore_ascii_case("screen"),
            }
        }
        if let Some(href) = href.filter(|_| sheet && !screen)
            && assets::check_name(href) == Ok(HeldKind::Stylesheet)
            && !found.iter().any(|f| f == href)
        {
            found.push(href.to_string());
        }
    }
    found
}

/// The image names in a page or a stylesheet: whatever stands between quotes,
/// brackets or spaces and reads as one. An address never does.
fn named_images(text: &str, found: &mut BTreeSet<String>) {
    let separator = |c: char| c.is_whitespace() || "\"'()<>=,;&".contains(c);
    for word in text.split(separator) {
        let name = word.strip_prefix("./").unwrap_or(word);
        // The extension first: it settles nearly every word cheaply.
        if assets::kind_of(name) == Some(HeldKind::Image) && assets::check_name(name).is_ok() {
            found.insert(name.to_string());
        }
    }
}

/// The assets a page names, in itself, in `sheets` and in the stylesheets it
/// links to, that the library holds and the request did not send: stylesheets
/// in the page's order, then images.
fn from_library(
    html: &str,
    sheets: &[&str],
    sent: &[Document],
    library: &AssetDirs,
) -> Result<Vec<Document>> {
    if library.is_empty() {
        return Ok(Vec::new());
    }
    let sent: BTreeSet<&str> = sent.iter().map(|d| d.name.as_str()).collect();
    let held = |name: &str, count: usize| -> Result<Option<Document>> {
        if sent.contains(name) {
            return Ok(None);
        }
        let Some(bytes) = library.read(name).map_err(Error::InvalidRequest)? else {
            return Ok(None);
        };
        if count >= MAX_ASSETS {
            return Err(Error::InvalidRequest(format!(
                "the page names more than the {MAX_ASSETS} assets one conversion may carry"
            )));
        }
        Ok(Some(Document::new(name, bytes)))
    };
    let mut found = Vec::new();
    // A template that prints a name escapes its slashes.
    static SLASH: LazyLock<Regex> =
        LazyLock::new(|| Regex::new("(?i)&(?:#x0*2f|#0*47|sol);").expect("a valid pattern"));
    let html = &*SLASH.replace_all(html, "/");
    for name in linked_stylesheets(html) {
        found.extend(held(&name, found.len())?);
    }
    let mut images = BTreeSet::new();
    named_images(html, &mut images);
    for sheet in sheets {
        named_images(sheet, &mut images);
    }
    for sheet in &found {
        named_images(&String::from_utf8_lossy(&sheet.bytes), &mut images);
    }
    for name in images {
        if kind_of(&Document::new(name.as_str(), Bytes::new())).is_some() {
            found.extend(held(&name, found.len())?);
        }
    }
    Ok(found)
}

/// The indexes of the `families` that `texts` name, in any case. One pass over
/// the text finds every name, however many there are; a name that turns up
/// somewhere other than a `font-family` costs only an unused font.
fn named_families<'a>(texts: &[&str], families: impl Iterator<Item = &'a str>) -> BTreeSet<usize> {
    let Ok(finder) = aho_corasick::AhoCorasick::builder()
        .ascii_case_insensitive(true)
        .build(families)
    else {
        return BTreeSet::new();
    };
    let mut named = BTreeSet::new();
    for text in texts {
        for found in finder.find_overlapping_iter(*text) {
            named.insert(found.pattern().as_usize());
        }
    }
    named
}

/// The fonts of the request's library whose families `texts` name, read from
/// their files, within the same budget as stand-ins. A file that can't be read
/// is left out.
fn library_fonts(texts: &[&str], library: &[LibraryFont]) -> Vec<Vec<u8>> {
    let families: Vec<(usize, &str)> = library
        .iter()
        .enumerate()
        .flat_map(|(at, font)| font.faces.iter().map(move |f| (at, f.family.as_str())))
        .collect();
    if families.is_empty() {
        return Vec::new();
    }
    let named: BTreeSet<usize> = named_families(texts, families.iter().map(|(_, f)| *f))
        .into_iter()
        .map(|i| families[i].0)
        .collect();
    let mut total = 0usize;
    let mut out = Vec::new();
    for font in named.into_iter().map(|at| &library[at]) {
        let Ok(size) = std::fs::metadata(&font.path).map(|m| m.len() as usize) else {
            continue;
        };
        if total + size > MAX_STAND_IN_BYTES {
            break;
        }
        if let Ok(bytes) = std::fs::read(&font.path) {
            total += bytes.len();
            out.push(bytes);
        }
    }
    out
}

/// The stand-ins in `plan` for families that `texts` (the page and its
/// stylesheets) name, as copies of their faces under the family's name. A
/// family a font sent with the request or its library already has is left
/// alone, and so is a face that cannot be read.
fn stand_in_fonts(
    texts: &[&str],
    sent: &[Document],
    library: &[LibraryFont],
    plan: &[StandIn],
) -> Vec<Vec<u8>> {
    if plan.is_empty() {
        return Vec::new();
    }
    let named = named_families(texts, plan.iter().map(|s| s.family.as_str()));
    if named.is_empty() {
        return Vec::new();
    }
    let sent: BTreeSet<String> = sent
        .iter()
        .filter(|doc| kind_of(doc) == Some(AssetKind::Font))
        .filter_map(|doc| crate::fonts::faces_of(&doc.bytes))
        .flatten()
        .chain(library.iter().flat_map(|font| font.faces.iter().cloned()))
        .map(|face| face.family.to_lowercase())
        .collect();
    // The files read count against the same budget as the copies, and a file
    // is read only when its size, taken first, still fits in it.
    let mut files: std::collections::BTreeMap<&std::path::Path, Option<Vec<u8>>> =
        Default::default();
    let (mut out, mut total, mut read) = (Vec::new(), 0usize, 0usize);
    for stand_in in named
        .into_iter()
        .map(|i| &plan[i])
        .filter(|s| !sent.contains(&s.family.to_lowercase()))
        .take(MAX_STAND_INS)
    {
        for face in &stand_in.faces {
            let data = files.entry(face.path.as_path()).or_insert_with(|| {
                let size = std::fs::metadata(&face.path).ok()?.len() as usize;
                if size > crate::sfnt::MAX_INPUT || read + size > MAX_STAND_IN_BYTES {
                    return None;
                }
                let bytes = std::fs::read(&face.path).ok()?;
                read += bytes.len();
                Some(bytes)
            });
            let Some(font) = data
                .as_deref()
                .and_then(|data| crate::sfnt::renamed(data, face.index, &stand_in.family))
            else {
                continue;
            };
            total += font.len();
            if total > MAX_STAND_IN_BYTES {
                return out;
            }
            out.push(font);
        }
    }
    out
}

/// Lays out `html` and writes it as a PDF. Images are found by the file name
/// in `src`; a linked stylesheet applies where its link is, and one sent but
/// not linked after the page's own; fonts join the system's. What the page
/// names and the request did not send comes from the library.
pub fn to_pdf(html: &[u8], assets: &[Document], options: &HtmlOptions) -> Result<Vec<u8>> {
    render(html, assets, options, |doc| doc).map(|output| output.pdf)
}

/// The images and stylesheets a page may name, by file name. A name written
/// as `./logo.png` finds `logo.png`.
struct Assets(HashMap<String, Vec<u8>>);

impl fagus::ResourceLoader for Assets {
    fn load(&self, url: &str) -> Option<Vec<u8>> {
        let name = url.strip_prefix("./").unwrap_or(url);
        self.0.get(name).cloned()
    }
}

/// Where a style rule can go at the very start of a page without changing it:
/// after a byte order mark, an XML declaration and a doctype, since anything
/// ahead of the doctype would put the page in quirks mode.
fn head_insertion_point(html: &str) -> usize {
    let mut at = html
        .strip_prefix('\u{feff}')
        .map_or(0, |_| '\u{feff}'.len_utf8());
    let skip_space = |at: usize| at + (html[at..].len() - html[at..].trim_start().len());
    at = skip_space(at);
    if html[at..].starts_with("<?xml")
        && let Some(end) = html[at..].find("?>")
    {
        at = skip_space(at + end + 2);
    }
    if html[at..].len() >= 9
        && html.as_bytes()[at..at + 9].eq_ignore_ascii_case(b"<!doctype")
        && let Some(end) = html[at..].find('>')
    {
        at += end + 1;
    }
    at
}

/// The memory budget of one page: half the address space the render worker
/// may use, so a page that needs too much fails with a message before the
/// worker runs out. Fagus's own default where there is no limit.
fn memory_budget() -> fagus::Limits {
    #[cfg(unix)]
    {
        let mut limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: getrlimit only writes the struct it is given.
        if unsafe { libc::getrlimit(libc::RLIMIT_AS, &mut limit) } == 0
            && limit.rlim_cur != libc::RLIM_INFINITY
        {
            // `rlim_t` is a u64 on the platforms the image is built for, and
            // narrower on some others.
            #[allow(clippy::unnecessary_cast)]
            let current = limit.rlim_cur as u64;
            return fagus::Limits::new().memory(Some(current / 2));
        }
    }
    fagus::Limits::new()
}

/// Lays out `html` with Fagus, with a last change to the document before it
/// is rendered (a fixed creation date, a layout report) for tests.
fn render(
    html: &[u8],
    assets: &[Document],
    options: &HtmlOptions,
    finish: impl FnOnce(fagus::Document) -> fagus::Document,
) -> Result<fagus::Output> {
    check_assets(assets)?;
    let html = std::str::from_utf8(html)
        .map_err(|_| Error::InvalidRequest("the HTML is not valid UTF-8".into()))?;
    let sheets: Vec<&str> = assets
        .iter()
        .filter(|doc| kind_of(doc) == Some(AssetKind::Css))
        .filter_map(|doc| std::str::from_utf8(&doc.bytes).ok())
        .collect();
    let held = from_library(html, &sheets, assets, &options.library)?;
    let linked: BTreeSet<String> = linked_stylesheets(html).into_iter().collect();

    let mut engine = fagus::Engine::new();
    engine.add_system_fonts();
    engine.set_limits(memory_budget());
    let mut found = HashMap::new();
    let mut unlinked = Vec::new();
    // Held assets first, so a sent one of the same name replaces it.
    for doc in held.iter().chain(assets) {
        match kind_of(doc) {
            Some(AssetKind::Image) => {
                found.insert(doc.name.clone(), doc.bytes.to_vec());
            }
            Some(AssetKind::Css) => {
                let css = std::str::from_utf8(&doc.bytes).map_err(|_| {
                    Error::InvalidRequest(format!("stylesheet '{}' is not UTF-8", doc.name))
                })?;
                if linked.contains(&doc.name) {
                    found.insert(doc.name.clone(), css.as_bytes().to_vec());
                } else {
                    unlinked.push((doc.name.clone(), css.to_string()));
                }
            }
            Some(AssetKind::Font) => {
                engine
                    .add_font_data(doc.bytes.to_vec())
                    .map_err(|e| Error::InvalidRequest(format!("font '{}': {e}", doc.name)))?;
            }
            None => unreachable!("checked above"),
        }
    }
    let held_sheets: Vec<String> = held
        .iter()
        .filter(|doc| kind_of(doc) == Some(AssetKind::Css))
        .map(|doc| String::from_utf8_lossy(&doc.bytes).into_owned())
        .collect();
    let mut texts: Vec<&str> = vec![html];
    texts.extend(sheets.iter().copied());
    texts.extend(held_sheets.iter().map(String::as_str));
    // A font Fagus refuses only loses the page that font, never its PDF.
    for font in library_fonts(&texts, &options.library_fonts) {
        let _ = engine.add_font_data(font);
    }
    for font in stand_in_fonts(&texts, assets, &options.library_fonts, &options.stand_ins) {
        let _ = engine.add_font_data(font);
    }

    // Landscape turns the default page only: it goes ahead of the page's own
    // styles, so an `@page { size }` rule of the page wins over it.
    let page = if options.landscape && options.paper_size.is_none() {
        let at = head_insertion_point(html);
        format!(
            "{}<style>@page {{ size: A4 landscape }}</style>{}",
            &html[..at],
            &html[at..]
        )
    } else {
        html.to_string()
    };
    let mut doc = fagus::Document::html(page).loader(Arc::new(Assets(found)));
    for (name, css) in unlinked {
        doc = doc.stylesheet(name, css);
    }
    // The request's paper and margins win over the page's `@page` rules. Fagus
    // drops a `size` marked `!important`, so the size comes after the page's
    // rules under each page selector they could use; margins can be marked.
    if let Some(paper) = options.paper_size {
        let (width, height) = paper.points();
        let rules: String = ["", ":first", ":left", ":right", ":blank"]
            .iter()
            .map(|selector| format!("@page {selector} {{ size: {width}pt {height}pt }}\n"))
            .collect();
        doc = doc.stylesheet("rusticdoc-paper.css", rules);
    }
    if let Some(margins) = options.margins {
        let paper = options
            .paper_size
            .unwrap_or(crate::page::A4.oriented(options.landscape));
        margins.check_fit(paper)?;
        let [top, right, bottom, left] = margins.points();
        doc = doc.stylesheet(
            "rusticdoc-margins.css",
            format!("@page {{ margin: {top}pt {right}pt {bottom}pt {left}pt !important }}"),
        );
    }
    if options.pdfua {
        doc = doc.accessible();
    }
    engine.render(&finish(doc)).map_err(engine_error)
}

/// A Fagus failure as the client should hear it: a page too large is a 413,
/// a page that can't meet PDF/UA a 422 that says why, anything else the
/// engine's fault.
fn engine_error(error: fagus::Error) -> Error {
    match error {
        fagus::Error::MemoryBudget { .. } => Error::Status(
            413,
            "The document needs more memory than one render may use.".into(),
        ),
        fagus::Error::TimeLimit { .. } => Error::Status(
            422,
            "The document used more time than one render may use.".into(),
        ),
        fagus::Error::Pdf(fagus::PdfError::Conformance {
            standard, problems, ..
        }) => Error::Status(
            422,
            format!("The page does not meet {standard}: {problems}"),
        ),
        other => Error::Engine {
            engine: "fagus",
            message: other.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A monospaced Latin face on this machine, which is never the face a page
    /// falls back to, from a few that common systems have. Any monospaced face
    /// will not do: Noto Color Emoji is one, and draws no letters.
    fn some_monospaced_face() -> Option<(std::path::PathBuf, u32, String)> {
        const KNOWN: &[&str] = &[
            "DejaVu Sans Mono",
            "Liberation Mono",
            "Noto Sans Mono",
            "Ubuntu Mono",
            "Menlo",
            "Courier New",
        ];
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        KNOWN.iter().find_map(|wanted| {
            db.faces().find_map(|face| match &face.source {
                fontdb::Source::File(path)
                    if face.families.iter().any(|(name, _)| name == wanted)
                        && face.weight == fontdb::Weight::NORMAL
                        && face.style == fontdb::Style::Normal =>
                {
                    Some((path.clone(), face.index, face.post_script_name.clone()))
                }
                _ => None,
            })
        })
    }

    #[test]
    fn a_page_naming_a_font_it_lacks_gets_the_stand_in() {
        let Some((path, index, postscript)) = some_monospaced_face() else {
            eprintln!("no known monospaced font on this machine; skipped");
            return;
        };
        let plan = vec![StandIn {
            family: "Nowhere Grotesk".into(),
            faces: vec![crate::fonts::FaceFile { path, index }],
        }];
        let options = HtmlOptions {
            stand_ins: plan.clone(),
            ..HtmlOptions::default()
        };
        let page = br#"<p style="font: 14pt 'nowhere grotesk'">Hamburgefonstiv</p>"#;
        let used = fonts_in(&to_pdf(page, &[], &options).unwrap());
        assert!(used.contains(&postscript), "{used:?} lacks {postscript}");
        // A page that names none of them gets none of them.
        assert!(stand_in_fonts(&["<p>plain</p>"], &[], &[], &plan).is_empty());
        // A stylesheet counts as much as the page.
        assert_eq!(
            stand_in_fonts(
                &["<p>x</p>", "p { font-family: Nowhere Grotesk }"],
                &[],
                &[],
                &plan
            )
            .len(),
            1
        );
        let without = fonts_in(&to_pdf(page, &[], &HtmlOptions::default()).unwrap());
        assert!(
            !without.contains(&postscript),
            "the stand-in made the difference"
        );
    }

    #[test]
    fn a_page_naming_a_family_in_its_font_library_is_drawn_with_it() {
        let Some((path, index, postscript)) = some_monospaced_face() else {
            eprintln!("no known monospaced font on this machine; skipped");
            return;
        };
        let renamed =
            crate::sfnt::renamed(&std::fs::read(path).unwrap(), index, "Brand Grotesk").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("brand.ttf");
        std::fs::write(&file, &renamed).unwrap();
        let font = LibraryFont {
            path: file,
            faces: crate::fonts::faces_of(&renamed).unwrap(),
        };
        // It would be a stand-in's family too: the library's font wins.
        let options = HtmlOptions {
            library_fonts: vec![font.clone()],
            stand_ins: vec![StandIn {
                family: "Brand Grotesk".into(),
                faces: Vec::new(),
            }],
            ..HtmlOptions::default()
        };
        let page = br#"<p style="font: 14pt 'brand grotesk'">Hamburgefonstiv</p>"#;
        let used = fonts_in(&to_pdf(page, &[], &options).unwrap());
        assert!(used.contains(&postscript), "{used:?} lacks {postscript}");
        let texts = [std::str::from_utf8(page).unwrap()];
        assert!(stand_in_fonts(&texts, &[], &options.library_fonts, &options.stand_ins).is_empty());
        // A page that doesn't name it carries nothing of it.
        assert!(library_fonts(&["<p>plain</p>"], &[font]).is_empty());
        let without = fonts_in(&to_pdf(page, &[], &HtmlOptions::default()).unwrap());
        assert!(
            !without.contains(&postscript),
            "the library made the difference"
        );
    }

    #[test]
    fn engines_parse_and_assets_are_checked() {
        assert_eq!(HtmlEngine::parse("Fagus").unwrap(), HtmlEngine::Fagus);
        // The engine before Fagus, by its old name.
        assert_eq!(HtmlEngine::parse("fulgur").unwrap(), HtmlEngine::Fagus);
        assert_eq!(
            serde_json::from_str::<HtmlEngine>("\"fulgur\"").unwrap(),
            HtmlEngine::Fagus
        );
        assert_eq!(
            HtmlEngine::parse("libreoffice").unwrap(),
            HtmlEngine::LibreOffice
        );
        assert!(HtmlEngine::parse("chrome").is_err());
        assert!(check_assets(&[Document::new("logo.png", vec![])]).is_ok());
        let err = check_assets(&[Document::new("macro.js", vec![])]).unwrap_err();
        assert!(err.to_string().contains("macro.js"), "{err}");
        assert!(is_html(&Document::new("a.HTML", vec![])));
        assert!(is_html(&Document::new("a.htm", vec![])));
        assert!(!is_html(&Document::new("a.docx", vec![])));
    }

    #[test]
    fn a_page_becomes_a_pdf_and_nothing_outside_is_read() {
        let html = br#"<!doctype html><html><body>
            <h1>Invoice INV-2041</h1>
            <img src="file:///etc/passwd"><img src="http://127.0.0.1:9/x.png">
            <link rel="stylesheet" href="file:///etc/passwd">
            </body></html>"#;
        let pdf = to_pdf(html, &[], &HtmlOptions::default()).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        let doc = lopdf::Document::load_mem(&pdf).unwrap();
        assert_eq!(doc.get_pages().len(), 1);
        assert!(!String::from_utf8_lossy(&pdf).contains("root:"));
    }

    #[test]
    fn the_same_page_gives_the_same_bytes() {
        // With the creation date fixed: otherwise it is the time of the render.
        let html = b"<p>Same every time</p>";
        let render_at_noon = || {
            render(html, &[], &HtmlOptions::default(), |doc| {
                doc.created(fagus::Date::new(2026, 12, 5, 12, 0, 0))
            })
            .unwrap()
            .pdf
        };
        assert_eq!(render_at_noon(), render_at_noon());
    }

    /// The fonts a PDF names, compressed object streams included.
    fn fonts_in(pdf: &[u8]) -> Vec<String> {
        crate::fonts::font_names_of(&lopdf::Document::load_mem(pdf).unwrap())
    }

    /// The page (from 1) where the element with `id` starts, and where on it,
    /// from the page's top left corner, as Fagus reports it.
    fn position(html: &[u8], options: &HtmlOptions, id: &str) -> (usize, f32, f32) {
        let output = render(html, &[], options, |doc| doc.report_layout(true)).unwrap();
        let layout = output.layout.expect("a layout report");
        let element = layout.element(id).expect("the element");
        let first = &element.boxes[0];
        (first.page, first.x, first.y)
    }

    /// The first page's MediaBox width and height, in points, rounded.
    fn page_size(pdf: &[u8]) -> (f32, f32) {
        let doc = lopdf::Document::load_mem(pdf).unwrap();
        let (_, page) = doc.get_pages().into_iter().next().unwrap();
        let media = doc
            .get_dictionary(page)
            .unwrap()
            .get(b"MediaBox")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_float().unwrap_or_else(|_| v.as_i64().unwrap() as f32))
            .collect::<Vec<_>>();
        ((media[2] - media[0]).round(), (media[3] - media[1]).round())
    }

    #[test]
    fn the_request_paper_wins_over_the_page_rule() {
        let html = b"<style>@page { size: A4; margin: 30mm }</style><p>Letter</p>";
        let letter = HtmlOptions {
            paper_size: Some(crate::page::PaperSize::parse("Letter").unwrap()),
            ..HtmlOptions::default()
        };
        assert_eq!(
            page_size(&to_pdf(html, &[], &letter).unwrap()),
            (612.0, 792.0)
        );
        // Landscape turns it, once.
        let wide = HtmlOptions {
            paper_size: letter.paper_size.map(|p| p.oriented(true)),
            landscape: true,
            ..HtmlOptions::default()
        };
        assert_eq!(
            page_size(&to_pdf(html, &[], &wide).unwrap()),
            (792.0, 612.0)
        );
        // With no paper in the request, the page's own rule still holds.
        assert_eq!(
            page_size(&to_pdf(html, &[], &HtmlOptions::default()).unwrap()),
            (595.0, 842.0)
        );
    }

    #[test]
    fn request_margins_move_the_text() {
        let html = b"<style>@page { margin: 10mm }</style><p id=t>Indented</p>";
        let (_, near, _) = position(html, &HtmlOptions::default(), "t");
        let options = HtmlOptions {
            margins: Some(crate::page::Margins::parse("10mm 10mm 10mm 50mm").unwrap()),
            ..HtmlOptions::default()
        };
        let (_, far, _) = position(html, &options, "t");
        // 40 mm is about 113 points.
        assert!((far - near - 113.4).abs() < 2.0, "{near} -> {far}");
    }

    #[test]
    fn margins_that_fill_the_default_page_are_refused() {
        let options = HtmlOptions {
            margins: Some(crate::page::Margins::parse("0 110mm").unwrap()),
            ..HtmlOptions::default()
        };
        let err = to_pdf(b"<p>x</p>", &[], &options).unwrap_err();
        assert!(err.is_client_error(), "{err}");
    }

    #[test]
    fn landscape_turns_the_default_page() {
        let html = b"<p>Wide</p>";
        let pdf = to_pdf(
            html,
            &[],
            &HtmlOptions {
                landscape: true,
                ..HtmlOptions::default()
            },
        )
        .unwrap();
        let doc = lopdf::Document::load_mem(&pdf).unwrap();
        let (_, page) = doc.get_pages().into_iter().next().unwrap();
        let media = doc
            .get_dictionary(page)
            .unwrap()
            .get(b"MediaBox")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_float().unwrap_or_else(|_| v.as_i64().unwrap() as f32))
            .collect::<Vec<_>>();
        assert!(media[2] > media[3], "{media:?}");
    }

    const DOT: &[u8] = &[
        0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0, 0,
        0, 1, 0, 0, 0, 1, 8, 2, 0, 0, 0, 0x90, 0x77, 0x53, 0xde, 0, 0, 0, 12, b'I', b'D', b'A',
        b'T', 8, 0xd7, 0x63, 0xf8, 0xcf, 0xc0, 0, 0, 3, 1, 1, 0, 0x18, 0xdd, 0x8d, 0xb0, 0, 0, 0,
        0, b'I', b'E', b'N', b'D', 0xae, 0x42, 0x60, 0x82,
    ];

    fn library(files: &[(&str, &[u8])]) -> (tempfile::TempDir, AssetDirs) {
        let dir = tempfile::tempdir().unwrap();
        for (name, bytes) in files {
            let path = dir.path().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }
        let dirs = AssetDirs {
            mounted: Some(dir.path().to_path_buf()),
            ..AssetDirs::default()
        };
        (dir, dirs)
    }

    fn names(docs: &[Document]) -> Vec<&str> {
        docs.iter().map(|d| d.name.as_str()).collect()
    }

    #[test]
    fn only_what_a_page_names_comes_from_the_library() {
        let (_dir, dirs) = library(&[
            ("logo.png", DOT),
            ("brand/mark.svg", b"<svg/>"),
            ("bg.jpg", b"jpg"),
            ("unused.png", DOT),
            ("cdn.png", DOT),
            ("photo.webp", b"webp"),
            ("brand.css", b"body { background: url('bg.jpg') }"),
            ("unlinked.css", b"p { color: red }"),
            ("screen.css", b""),
            ("off.css", b""),
        ]);
        let html = r#"<link rel="stylesheet" href="./brand.css"><link href=brand.css rel=stylesheet>
            <!-- <link rel="stylesheet" href="off.css"> -->
            <link rel="stylesheet" media="screen" href="screen.css">
            <link rel="icon" href="unlinked.css"> unlinked.css
            <img src="logo.png"><i style="background:url(&quot;brand/mark.svg&quot;)"></i>
            <img src="https://example.com/cdn.png"><img src="file:///etc/cdn.png">
            <img src="../logo.png"><img src="/logo.png"><img src="photo.webp"><img src="gone.png">"#;
        let found = from_library(html, &[], &[], &dirs).unwrap();
        assert_eq!(
            names(&found),
            [
                "brand.css",
                "bg.jpg",
                "brand/mark.svg",
                "logo.png",
                "photo.webp"
            ]
        );
        // What the request sends wins.
        let sent = [Document::new("logo.png", DOT.to_vec())];
        let found = from_library("<img src=logo.png>", &[], &sent, &dirs).unwrap();
        assert!(found.is_empty());
        // A name from a template's data has its slashes escaped.
        let found = from_library("<img src=\"brand&#x2f;mark.svg\">", &[], &[], &dirs).unwrap();
        assert_eq!(names(&found), ["brand/mark.svg"]);
        // A stylesheet that was sent may name an image that was not.
        let found = from_library("", &["a { content: url(logo.png) }"], &[], &dirs).unwrap();
        assert_eq!(names(&found), ["logo.png"]);
    }

    #[test]
    fn a_page_shows_an_image_from_the_library() {
        let (_dir, dirs) = library(&[("brand/logo.png", DOT)]);
        let html = br#"<img src="brand/logo.png" style="width:40px;height:40px">"#;
        let options = HtmlOptions {
            library: dirs,
            ..HtmlOptions::default()
        };
        let drawn = |pdf: &[u8]| {
            let doc = lopdf::Document::load_mem(pdf).unwrap();
            doc.objects.values().any(|object| {
                object.as_stream().is_ok_and(|stream| {
                    let subtype = stream.dict.get(b"Subtype");
                    subtype
                        .and_then(|s| s.as_name())
                        .is_ok_and(|s| s == b"Image")
                })
            })
        };
        assert!(drawn(&to_pdf(html, &[], &options).unwrap()));
        assert!(!drawn(&to_pdf(html, &[], &HtmlOptions::default()).unwrap()));
    }

    #[test]
    fn a_linked_stylesheet_applies_and_a_sent_one_comes_after_it() {
        let (_dir, dirs) = library(&[("page.css", b"@page { size: 100pt 200pt }")]);
        let html = br#"<link rel="stylesheet" href="page.css"><p>x</p>"#;
        let options = HtmlOptions {
            library: dirs,
            ..HtmlOptions::default()
        };
        let width = |pdf: &[u8]| {
            let doc = lopdf::Document::load_mem(pdf).unwrap();
            let (_, page) = doc.get_pages().into_iter().next().unwrap();
            let media = doc.get_dictionary(page).unwrap().get(b"MediaBox").unwrap();
            let right = &media.as_array().unwrap()[2];
            right
                .as_float()
                .unwrap_or_else(|_| right.as_i64().unwrap() as f32)
                .round()
        };
        assert_eq!(width(&to_pdf(html, &[], &options).unwrap()), 100.0);
        let sent = [Document::new(
            "other.css",
            b"@page { size: 300pt 400pt }".to_vec(),
        )];
        assert_eq!(width(&to_pdf(html, &sent, &options).unwrap()), 300.0);
    }

    #[test]
    fn landscape_yields_to_the_page_size_rule() {
        let options = HtmlOptions {
            landscape: true,
            ..HtmlOptions::default()
        };
        let ruled = b"<!DOCTYPE html><style>@page { size: A5 }</style><p>x</p>";
        assert_eq!(
            page_size(&to_pdf(ruled, &[], &options).unwrap()),
            (420.0, 595.0)
        );
        let plain = b"<!DOCTYPE html><p>x</p>";
        assert_eq!(
            page_size(&to_pdf(plain, &[], &options).unwrap()),
            (842.0, 595.0)
        );
    }

    #[test]
    fn the_landscape_rule_goes_after_the_doctype() {
        let at = |html: &str| head_insertion_point(html);
        assert_eq!(at("<p>x</p>"), 0);
        assert_eq!(at("<!DOCTYPE html><p>x</p>"), 15);
        assert_eq!(at("\u{feff}  <!doctype html>\n<p>"), 3 + 2 + 15);
        assert_eq!(
            at("<?xml version=\"1.0\"?>\n<!DOCTYPE html><html>"),
            21 + 1 + 15
        );
        assert_eq!(at("<!-- a comment --><p>"), 0);
        // Nine bytes in, a character can be half read.
        assert_eq!(at("<!doctypé html><p>"), 0);
        assert_eq!(at("<!-- éé --><p>"), 0);
    }

    #[test]
    fn request_paper_and_margins_win_over_first_page_rules() {
        let html = b"<style>@page { size: A4; margin: 30mm }
            @page :first { size: A5; margin: 0 }</style><p id=t>Start</p>";
        let options = HtmlOptions {
            paper_size: Some(crate::page::PaperSize::parse("Letter").unwrap()),
            margins: Some(crate::page::Margins::parse("20mm 20mm 20mm 50mm").unwrap()),
            ..HtmlOptions::default()
        };
        assert_eq!(
            page_size(&to_pdf(html, &[], &options).unwrap()),
            (612.0, 792.0)
        );
        // 50 mm of margin and the body's own 8 pixels.
        let (_, x, _) = position(html, &options, "t");
        assert!((x - 147.7).abs() < 2.0, "{x}");
    }

    #[test]
    fn pdfua_says_what_the_page_lacks() {
        let options = HtmlOptions {
            pdfua: true,
            ..HtmlOptions::default()
        };
        let assets = [Document::new("dot.png", DOT.to_vec())];
        let err = to_pdf(b"<p>Untitled</p><img src=dot.png>", &assets, &options).unwrap_err();
        let Error::Status(422, message) = &err else {
            panic!("{err:?}");
        };
        for lack in ["title", "language", "alternative text"] {
            assert!(message.contains(lack), "{message}");
        }
        let fine =
            b"<html lang=en><title>Letter</title><p>Dear Amani</p><img src=dot.png alt=\"\">";
        assert!(to_pdf(fine, &assets, &options).is_ok());
    }

    #[test]
    fn footnotes_running_headers_and_page_references_lay_out() {
        let html = br##"<style>
            @page { size: A5; margin: 20mm; @top-center { content: element(head) } }
            header { position: running(head) }
            .note { float: footnote }
            h2 { break-before: page }
            a.ref::after { content: target-counter(attr(href), page) }
            </style>
            <header>Running</header>
            <p>See page <a class="ref" href="#two"></a>.<span class="note" id="note">A note.</span></p>
            <h2 id="two">Second</h2>"##;
        let options = HtmlOptions::default();
        let output = render(html, &[], &options, |doc| doc.report_layout(true)).unwrap();
        assert_eq!(output.pages, 2);
        // The footnote sits at the foot of the first page, not in the text,
        // and the reference names the page the heading went to.
        let (page, _, y) = position(html, &options, "note");
        assert_eq!(page, 1);
        assert!(y > 450.0, "the note starts at {y} of 595");
        assert_eq!(position(html, &options, "two").0, 2);
    }
}
