//! Fonts as data: what is loaded, what a template asks for, and what a PDF
//! used. Mounted fonts live in `RUSTICDOC_FONTS_DIR`; LibreOffice workers
//! see them through a generated fontconfig file.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::job::Document;

/// Largest part read when looking for font names.
const MAX_PART: u64 = 32 * 1024 * 1024;
/// Most font names reported for one PDF.
const MAX_NAMES: usize = 64;

/// A loaded font face.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontInfo {
    pub family: String,
    pub style: String,
    pub weight: u16,
    /// The file's base name, never a full path.
    pub file: String,
    /// True when it came from the mounted fonts directory.
    pub mounted: bool,
    /// The stored font this face belongs to, for deleting it. Absent for fonts
    /// in the image or the mounted directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// Every face fontconfig would find: the system's, the mounted directory's, and
/// those in the copy of the stored fonts, if there is one.
pub fn list(fonts_dir: &Path, stored_dir: Option<&Path>) -> Vec<FontInfo> {
    faces_in(&database(fonts_dir, stored_dir), fonts_dir, stored_dir)
}

fn database(fonts_dir: &Path, stored_dir: Option<&Path>) -> fontdb::Database {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    db.load_fonts_dir(fonts_dir);
    if let Some(dir) = stored_dir {
        db.load_fonts_dir(dir);
    }
    db
}

fn faces_in(db: &fontdb::Database, fonts_dir: &Path, stored_dir: Option<&Path>) -> Vec<FontInfo> {
    let mut out: Vec<FontInfo> = db
        .faces()
        .map(|face| {
            let path = match &face.source {
                fontdb::Source::File(p) => Some(p.clone()),
                _ => None,
            };
            FontInfo {
                family: face
                    .families
                    .first()
                    .map(|(n, _)| n.clone())
                    .unwrap_or_default(),
                style: format!("{:?}", face.style).to_ascii_lowercase(),
                weight: face.weight.0,
                file: path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_string(),
                id: path
                    .as_ref()
                    .filter(|p| stored_dir.is_some_and(|dir| p.starts_with(dir)))
                    .and_then(|p| p.file_stem())
                    .and_then(|stem| stem.to_str())
                    .map(str::to_string),
                mounted: path.is_some_and(|p| p.starts_with(fonts_dir)),
            }
        })
        .collect();
    out.sort_by(|a, b| (&a.family, a.weight, &a.style).cmp(&(&b.family, b.weight, &b.style)));
    out.dedup();
    out
}

/// A digest of the fonts directory's file names, sizes and modification
/// times, to tell whether a reload has anything to do. Bounded in depth and
/// in entries, so a huge mount cannot make this slow.
pub fn directory_signature(dir: &Path) -> String {
    use sha2::{Digest, Sha256};
    fn walk(dir: &Path, depth: u32, rows: &mut Vec<String>) {
        if depth > 8 || rows.len() > 20_000 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let path = entry.path();
            if meta.is_dir() {
                walk(&path, depth + 1, rows);
            } else {
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                rows.push(format!("{}|{}|{modified}", path.display(), meta.len()));
            }
        }
    }
    let mut rows = Vec::new();
    walk(dir, 0, &mut rows);
    rows.sort_unstable();
    hex::encode(Sha256::digest(rows.join("\n").as_bytes()))
}

/// One face of an uploaded font, as read from the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontFace {
    pub family: String,
    pub style: String,
    pub weight: u16,
}

/// A font ready to store: read, parsed, and named by its content.
#[derive(Debug, Clone)]
pub struct ParsedFont {
    /// Hex SHA-256 of the file.
    pub id: String,
    /// The name it was uploaded under, without any directory.
    pub file: String,
    pub bytes: bytes::Bytes,
    pub faces: Vec<FontFace>,
}

/// A file in an upload that was left out, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkippedFile {
    pub file: String,
    pub reason: String,
}

/// What an upload held.
#[derive(Debug, Default)]
pub struct FontUpload {
    pub fonts: Vec<ParsedFont>,
    pub skipped: Vec<SkippedFile>,
}

/// Most entries read from one ZIP of fonts.
const MAX_ZIP_ENTRIES: usize = 2_000;
/// Largest font accepted. The largest common files, CJK collections, are under this.
const MAX_FONT_BYTES: u64 = 128 * 1024 * 1024;
/// Most bytes one ZIP may expand to, however small it is. This is memory.
const MAX_UPLOAD_BYTES: u64 = 256 * 1024 * 1024;

/// The faces a file holds, or `None` when it is not a font that can be read.
pub fn faces_of(bytes: &[u8]) -> Option<Vec<FontFace>> {
    if !is_font(bytes) {
        return None;
    }
    let mut db = fontdb::Database::new();
    db.load_font_data(bytes.to_vec());
    let faces: Vec<FontFace> = db
        .faces()
        .filter_map(|face| {
            let family = face.families.first()?.0.trim().to_string();
            (!family.is_empty()).then(|| FontFace {
                family,
                style: format!("{:?}", face.style).to_ascii_lowercase(),
                weight: face.weight.0,
            })
        })
        .collect();
    (!faces.is_empty()).then_some(faces)
}

fn parse_font(file: &str, bytes: bytes::Bytes) -> Result<ParsedFont> {
    use sha2::{Digest, Sha256};
    let faces = faces_of(&bytes)
        .ok_or_else(|| Error::InvalidRequest(format!("'{file}' is not a font that can be read")))?;
    Ok(ParsedFont {
        id: hex::encode(Sha256::digest(&bytes)),
        file: crate::job::safe_file_name(file, "font"),
        bytes,
        faces,
    })
}

/// True for the extensions fontconfig is given. Others are reported, not guessed at.
fn has_font_extension(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [".ttf", ".otf", ".ttc"].iter().any(|e| lower.ends_with(e))
}

/// Reads an upload: one font file, or a ZIP of them, as [`each_font_in_zip`]
/// reads it.
pub fn unpack_upload(doc: &Document) -> Result<FontUpload> {
    if !doc.bytes.starts_with(b"PK") {
        if doc.bytes.len() as u64 > MAX_FONT_BYTES {
            return Err(Error::InvalidRequest(format!(
                "the upload is larger than {MAX_FONT_BYTES} bytes"
            )));
        }
        return Ok(FontUpload {
            fonts: vec![parse_font(&doc.name, doc.bytes.clone())?],
            skipped: Vec::new(),
        });
    }
    let mut fonts = Vec::new();
    let skipped = each_font_in_zip(doc, |font| {
        fonts.push(font);
        Ok::<_, Error>(())
    })?;
    Ok(FontUpload { fonts, skipped })
}

/// Hands each font in a ZIP to `take` as it is read, once for each distinct
/// file. A file named as a font that is not one fails the whole, so a broken
/// package is noticed; anything else, such as a licence, is returned as skipped.
/// Names in the archive are used only as labels, never as paths, and sizes are
/// counted as bytes come out rather than taken from its headers.
pub fn each_font_in_zip<E: From<Error>>(
    doc: &Document,
    mut take: impl FnMut(ParsedFont) -> std::result::Result<(), E>,
) -> std::result::Result<Vec<SkippedFile>, E> {
    if doc.bytes.len() as u64 > MAX_FONT_BYTES {
        return Err(Error::InvalidRequest(format!(
            "the upload is larger than {MAX_FONT_BYTES} bytes"
        ))
        .into());
    }
    let invalid =
        |e: zip::result::ZipError| Error::InvalidRequest(format!("the ZIP cannot be read: {e}"));
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(doc.bytes.as_ref())).map_err(invalid)?;
    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(Error::InvalidRequest(format!(
            "the ZIP has more than {MAX_ZIP_ENTRIES} entries"
        ))
        .into());
    }
    let mut skipped = Vec::new();
    let mut seen = BTreeSet::new();
    let mut total = 0u64;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(invalid)?;
        let path = entry.name().map_err(invalid)?.to_string();
        let base = crate::job::safe_file_name(&path, "file");
        let hidden = base.starts_with('.') || path.split(['/', '\\']).any(|p| p == "__MACOSX");
        if entry.is_dir() || hidden {
            continue;
        }
        let skip = |reason: &str| SkippedFile {
            file: base.clone(),
            reason: reason.to_string(),
        };
        if entry.is_symlink() {
            skipped.push(skip("a link, not a file"));
            continue;
        }
        if !has_font_extension(&base) {
            let lower = base.to_ascii_lowercase();
            let web = [".woff", ".woff2", ".eot", ".pfb", ".pfa"];
            skipped.push(skip(if web.iter().any(|e| lower.ends_with(e)) {
                "this font format is not supported; use TTF, OTF or TTC"
            } else {
                "not a font"
            }));
            continue;
        }
        let mut bytes = Vec::new();
        (&mut entry)
            .take(MAX_FONT_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| {
                Error::InvalidRequest(format!("'{base}' cannot be read from the ZIP: {e}"))
            })?;
        if bytes.len() as u64 > MAX_FONT_BYTES {
            return Err(Error::InvalidRequest(format!(
                "'{base}' is larger than {MAX_FONT_BYTES} bytes"
            ))
            .into());
        }
        total += bytes.len() as u64;
        if total > MAX_UPLOAD_BYTES {
            return Err(Error::InvalidRequest(format!(
                "the ZIP expands to more than {MAX_UPLOAD_BYTES} bytes"
            ))
            .into());
        }
        let font = parse_font(&base, bytes.into())?;
        if seen.insert(font.id.clone()) {
            take(font)?;
        }
    }
    if seen.is_empty() {
        return Err(Error::InvalidRequest("the ZIP holds no TTF, OTF or TTC fonts".into()).into());
    }
    Ok(skipped)
}

/// A font a request's library holds: its file, and the faces in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryFont {
    pub path: std::path::PathBuf,
    pub faces: Vec<FontFace>,
}

/// True for a TrueType, OpenType or collection file, by its magic bytes.
pub fn is_font(bytes: &[u8]) -> bool {
    matches!(
        bytes.get(..4),
        Some([0, 1, 0, 0]) | Some(b"OTTO") | Some(b"true") | Some(b"ttcf")
    )
}

/// The font families an Office document names. Empty for other formats or
/// a file that cannot be read: this feeds warnings, never failures.
pub fn referenced(doc: &Document) -> Vec<String> {
    let ext = doc.extension();
    let parts: &[&str] = match ext.as_str() {
        "docx" => &[
            "word/document.xml",
            "word/styles.xml",
            "word/theme/theme1.xml",
        ],
        "xlsx" => &["xl/styles.xml"],
        "pptx" => &["ppt/theme/theme1.xml"],
        "odt" | "ods" | "odp" => &["content.xml", "styles.xml"],
        _ => return Vec::new(),
    };
    let Ok(mut archive) = zip::ZipArchive::new(std::io::Cursor::new(doc.bytes.as_ref())) else {
        return Vec::new();
    };
    let mut names = BTreeSet::new();
    for part in parts {
        let Ok(file) = archive.by_name(part) else {
            continue;
        };
        let mut xml = String::new();
        if file.take(MAX_PART).read_to_string(&mut xml).is_err() {
            continue;
        }
        let needles: &[&str] = match ext.as_str() {
            "docx" => &["w:ascii=\"", "w:hAnsi=\"", "<a:latin typeface=\""],
            "xlsx" => &["<name val=\""],
            "pptx" => &["<a:latin typeface=\""],
            _ => &["svg:font-family=\""],
        };
        for needle in needles {
            collect(&xml, needle, &mut names);
        }
    }
    names.into_iter().collect()
}

fn collect(xml: &str, needle: &str, out: &mut BTreeSet<String>) {
    let mut rest = xml;
    while let Some(at) = rest.find(needle) {
        rest = &rest[at + needle.len()..];
        let Some(end) = rest.find('"') else {
            return;
        };
        let name = rest[..end]
            .replace("&apos;", "")
            .replace("&quot;", "")
            .replace("&amp;", "&")
            .replace('\'', "");
        let name = name.trim();
        // `+mn-lt` and friends are references to a theme, not fonts.
        if !name.is_empty() && !name.starts_with('+') {
            out.insert(name.to_string());
        }
        rest = &rest[end..];
    }
}

/// The image's stand-ins that keep a font's widths, so a document keeps its line
/// breaks: Calibri to Carlito and the like. Compiled in so the report below
/// agrees with what LibreOffice will substitute.
const FONTS_CONF: &str = include_str!("../../../deploy/fonts.conf");

/// The image's stand-ins that only keep a font's style, sans-serif for a
/// sans-serif font and so on. Its widths differ, so a font served by one of
/// these still counts as missing.
const CLASS_CONF: &str = include_str!("../../../deploy/fonts-class.conf");

/// fontconfig's own metric aliases (Helvetica, Times and Courier to their
/// Liberation equivalents, and the like), where the host has them. They are
/// read from the system rather than copied, so the report follows the
/// fontconfig that will actually render.
const SYSTEM_ALIAS_FILES: &[&str] = &[
    "/etc/fonts/conf.d/30-metric-aliases.conf",
    "/usr/share/fontconfig/conf.avail/30-metric-aliases.conf",
];

/// Most rule files read from the operator's directory, and the largest read.
const MAX_RULE_FILES: usize = 1_000;
const MAX_RULE_BYTES: u64 = 1024 * 1024;

/// Generic CSS families. An alias from one of these is never a stand-in for a
/// named font.
const GENERIC_FAMILIES: &[&str] = &[
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "system-ui",
    "emoji",
    "math",
];

/// Where a stand-in rule comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleSource {
    /// The image's fontconfig, or the system's metric aliases.
    Image,
    /// A file in `RUSTICDOC_FONT_RULES_DIR`.
    Operator,
}

/// One `<alias>`: a family and the families accepted in its place, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alias {
    pub family: String,
    pub stand_ins: Vec<String>,
    /// True when the stand-ins keep the family's widths.
    pub metric: bool,
    pub source: RuleSource,
}

/// The stand-in rules both engines follow, in the order fontconfig reads them.
#[derive(Debug, Clone, Default)]
pub struct Rules {
    pub aliases: Vec<Alias>,
    /// Files in the operator's directory that fontconfig skips, because only
    /// names that start with a digit and end in `.conf` are read.
    pub ignored: Vec<String>,
}

impl Rules {
    /// The image's rules, the system's metric aliases, then the files in the
    /// operator's directory, if one is set.
    pub fn load(operator_dir: Option<&Path>) -> Self {
        let mut rules = Self::default();
        let mut add = |conf: &str, metric: bool, source: RuleSource| {
            rules
                .aliases
                .extend(
                    parse_aliases(conf)
                        .into_iter()
                        .map(|(family, stand_ins)| Alias {
                            family,
                            stand_ins,
                            metric,
                            source,
                        }),
                );
        };
        if let Some(system) = SYSTEM_ALIAS_FILES
            .iter()
            .find_map(|path| std::fs::read_to_string(path).ok())
        {
            add(&system, true, RuleSource::Image);
        }
        add(FONTS_CONF, true, RuleSource::Image);
        add(CLASS_CONF, false, RuleSource::Image);
        if let Some(dir) = operator_dir {
            let (files, ignored) = rule_files(dir);
            for path in files {
                let Ok(file) = std::fs::File::open(&path) else {
                    continue;
                };
                let mut conf = String::new();
                if file.take(MAX_RULE_BYTES).read_to_string(&mut conf).is_ok() {
                    add(&conf, false, RuleSource::Operator);
                }
            }
            rules.ignored = ignored;
        }
        rules
    }

    /// The loaded family that `family` is drawn with through these rules, if
    /// any, whether the stand-in keeps its widths, and whose rule it is.
    /// fontconfig puts a later rule's stand-ins ahead of an earlier one's, so
    /// later rules win here; it follows chains of aliases (Courier to Courier
    /// New to Liberation Mono), so this does too, a few steps deep and never
    /// round a loop.
    fn resolve(
        &self,
        family: &str,
        have: &BTreeMap<String, String>,
    ) -> Option<(String, bool, RuleSource)> {
        self.resolve_from(&family.to_lowercase(), have, &mut BTreeSet::new(), 0)
    }

    fn resolve_from(
        &self,
        family: &str,
        have: &BTreeMap<String, String>,
        seen: &mut BTreeSet<String>,
        depth: u8,
    ) -> Option<(String, bool, RuleSource)> {
        if depth >= 4 || !seen.insert(family.to_string()) {
            return None;
        }
        for alias in self
            .aliases
            .iter()
            .rev()
            .filter(|a| a.family.to_lowercase() == family)
        {
            for next in &alias.stand_ins {
                let next = next.to_lowercase();
                if let Some(name) = have.get(&next) {
                    return Some((name.clone(), alias.metric, alias.source));
                }
                if let Some((name, metric, _)) = self.resolve_from(&next, have, seen, depth + 1) {
                    return Some((name, alias.metric && metric, alias.source));
                }
            }
        }
        None
    }
}

/// The rule files fontconfig reads from `dir`, in its order, and the names of
/// the files it skips. Hidden entries, such as a Kubernetes volume's `..data`,
/// are neither.
fn rule_files(dir: &Path) -> (Vec<std::path::PathBuf>, Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (Vec::new(), Vec::new());
    };
    let (mut read, mut ignored) = (Vec::new(), Vec::new());
    for entry in entries.flatten().take(MAX_RULE_FILES) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_file = std::fs::metadata(entry.path()).is_ok_and(|m| m.is_file());
        if name.starts_with('.') || !is_file {
            continue;
        }
        if name.starts_with(|c: char| c.is_ascii_digit()) && name.ends_with(".conf") {
            read.push(entry.path());
        } else {
            ignored.push(name);
        }
    }
    read.sort();
    ignored.sort();
    (read, ignored)
}

/// The `<alias>` rules in a fontconfig file: each one's first family, and the
/// families it names after it.
fn parse_aliases(conf: &str) -> Vec<(String, Vec<String>)> {
    let families = |xml: &str| -> Vec<String> {
        xml.split("<family>")
            .skip(1)
            .filter_map(|rest| rest.split_once("</family>"))
            .map(|(name, _)| {
                name.trim()
                    .replace("&amp;", "&")
                    .replace("&apos;", "'")
                    .replace("&quot;", "\"")
            })
            .filter(|name| !name.is_empty())
            .collect()
    };
    let without_comments = strip_comments(conf);
    without_comments
        .split("<alias")
        .skip(1)
        .filter_map(|rest| rest.split_once("</alias>").map(|(body, _)| body))
        .filter_map(|body| {
            let mut names = families(body);
            (!names.is_empty()).then(|| {
                let from = names.remove(0);
                (from, names)
            })
        })
        .collect()
}

fn strip_comments(conf: &str) -> String {
    let mut out = String::with_capacity(conf.len());
    let mut rest = conf;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        match rest[start..].find("-->") {
            Some(end) => rest = &rest[start + end + 3..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// One face of a font file, for reading it again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceFile {
    pub path: std::path::PathBuf,
    /// The face's index in a collection; 0 for a lone font.
    pub index: u32,
}

/// A family the service lacks and the faces that stand in for it. HTML layout
/// finds fonts by name alone, so these faces are given to it under the
/// family's name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandIn {
    pub family: String,
    pub faces: Vec<FaceFile>,
}

/// Where the catalog looks.
#[derive(Debug, Clone, Default)]
pub struct CatalogDirs {
    pub fonts_dir: std::path::PathBuf,
    /// The copy of the stored fonts, when there is a store.
    pub stored_dir: Option<std::path::PathBuf>,
    /// `RUSTICDOC_FONT_RULES_DIR`, when set.
    pub rules_dir: Option<std::path::PathBuf>,
}

/// What the service draws with: the loaded faces, the stand-in rules, and the
/// stand-ins HTML layout needs.
#[derive(Debug, Default)]
pub struct Catalog {
    pub faces: Vec<FontInfo>,
    pub rules: Rules,
    pub stand_ins: Vec<StandIn>,
}

impl Catalog {
    /// This catalog with the faces of a request's font library loaded as well,
    /// as they are for that request: a family the library holds is served, and
    /// needs no stand-in.
    pub fn with_library(&self, fonts: &[LibraryFont]) -> Catalog {
        let added: Vec<FontInfo> = fonts
            .iter()
            .flat_map(|font| {
                let file = font
                    .path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_string();
                font.faces.iter().map(move |face| FontInfo {
                    family: face.family.clone(),
                    style: face.style.clone(),
                    weight: face.weight,
                    file: file.clone(),
                    mounted: false,
                    id: None,
                })
            })
            .collect();
        let held: BTreeSet<String> = added.iter().map(|f| f.family.to_lowercase()).collect();
        Catalog {
            faces: self.faces.iter().cloned().chain(added).collect(),
            rules: self.rules.clone(),
            stand_ins: self
                .stand_ins
                .iter()
                .filter(|s| !held.contains(&s.family.to_lowercase()))
                .cloned()
                .collect(),
        }
    }
}

/// Reads the fonts and rules under `dirs`. This is slow: every font file is
/// opened.
pub fn scan(dirs: &CatalogDirs) -> Catalog {
    let db = database(&dirs.fonts_dir, dirs.stored_dir.as_deref());
    let faces = faces_in(&db, &dirs.fonts_dir, dirs.stored_dir.as_deref());
    let rules = Rules::load(dirs.rules_dir.as_deref());
    let have = loaded_names(&faces);
    let mut files: BTreeMap<String, Vec<FaceFile>> = BTreeMap::new();
    for face in db.faces() {
        let (Some((family, _)), fontdb::Source::File(path)) = (face.families.first(), &face.source)
        else {
            continue;
        };
        let face = FaceFile {
            path: path.clone(),
            index: face.index,
        };
        let list = files.entry(family.to_lowercase()).or_default();
        if !list.contains(&face) {
            list.push(face);
        }
    }
    let mut seen = BTreeSet::new();
    let mut stand_ins = Vec::new();
    for alias in &rules.aliases {
        let lower = alias.family.to_lowercase();
        if have.contains_key(&lower)
            || GENERIC_FAMILIES.contains(&lower.as_str())
            || !seen.insert(lower.clone())
        {
            continue;
        }
        if let Some((target, _, _)) = rules.resolve(&alias.family, &have)
            && let Some(faces) = files.get(&target.to_lowercase())
        {
            stand_ins.push(StandIn {
                family: alias.family.clone(),
                faces: faces.clone(),
            });
        }
    }
    Catalog {
        faces,
        rules,
        stand_ins,
    }
}

/// Each loaded family, lowercased, with its name as the font gives it.
fn loaded_names(faces: &[FontInfo]) -> BTreeMap<String, String> {
    faces
        .iter()
        .map(|f| (f.family.to_lowercase(), f.family.clone()))
        .collect()
}

/// The catalog, scanned on first use and again when fonts or rules change.
/// Cheap to clone; clones share it.
#[derive(Debug, Clone, Default)]
pub struct FontCatalog {
    dirs: std::sync::Arc<CatalogDirs>,
    current: std::sync::Arc<std::sync::RwLock<Option<std::sync::Arc<Catalog>>>>,
    /// One scan at a time. Readers keep the last catalog while one runs.
    scanning: std::sync::Arc<tokio::sync::Mutex<()>>,
}

impl FontCatalog {
    pub fn new(dirs: CatalogDirs) -> Self {
        Self {
            dirs: std::sync::Arc::new(dirs),
            ..Default::default()
        }
    }

    pub fn dirs(&self) -> &CatalogDirs {
        &self.dirs
    }

    fn peek(&self) -> Option<std::sync::Arc<Catalog>> {
        self.current.read().ok().and_then(|c| c.clone())
    }

    /// The catalog, scanning first if nothing has yet.
    pub async fn get(&self) -> Result<std::sync::Arc<Catalog>> {
        if let Some(catalog) = self.peek() {
            return Ok(catalog);
        }
        let _scanning = self.scanning.lock().await;
        if let Some(catalog) = self.peek() {
            return Ok(catalog);
        }
        self.scan_now().await
    }

    /// Scans again. Until it ends, readers get the catalog from before.
    pub async fn refresh(&self) -> Result<std::sync::Arc<Catalog>> {
        let _scanning = self.scanning.lock().await;
        self.scan_now().await
    }

    async fn scan_now(&self) -> Result<std::sync::Arc<Catalog>> {
        let dirs = self.dirs.clone();
        let catalog = tokio::task::spawn_blocking(move || scan(&dirs))
            .await
            .map_err(|e| Error::Engine {
                engine: "fonts",
                message: e.to_string(),
            })?;
        let catalog = std::sync::Arc::new(catalog);
        if let Ok(mut current) = self.current.write() {
            *current = Some(catalog.clone());
        }
        Ok(catalog)
    }
}

/// Who decided what a font the service lacks is drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SubstituteSource {
    /// A stand-in in the image's rules.
    Image,
    /// A stand-in in the operator's rules.
    Operator,
    /// No rule: LibreOffice's own fallback.
    Fallback,
}

/// A font a template names that is not loaded, and what draws it instead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Substitute {
    pub family: String,
    /// The family that draws it, when that is known.
    pub drawn_with: Option<String>,
    /// True when the stand-in keeps the font's widths, and so its line breaks.
    pub metric_compatible: bool,
    pub source: SubstituteSource,
}

impl Substitute {
    /// True when nobody has vouched for the stand-in: the image's metric
    /// stand-ins and the operator's choices count, a guess at the style or a
    /// fallback does not.
    pub fn is_missing(&self) -> bool {
        !self.metric_compatible && self.source != SubstituteSource::Operator
    }
}

/// What LibreOffice in the image draws a font with when no rule names a
/// stand-in, in a document of `format`, as measured. Writer and Calc read the
/// style the document gives the font, from a Word font table or an Excel
/// font's `family`, and lean opposite ways: Writer gives Noto Sans only to a
/// font marked sans-serif (`swiss`) and Noto Serif to the rest, monospace
/// included, while Calc gives Noto Serif only to a font marked serif (`roman`)
/// and Noto Sans to the rest. Impress gives Noto Sans whatever the file says.
/// `None` where it hasn't been measured.
pub fn fallback_family(format: &str, hint: Option<&str>) -> Option<&'static str> {
    match (format, hint) {
        ("docx", Some("swiss")) => Some("Noto Sans"),
        ("docx", _) => Some("Noto Serif"),
        ("xlsx", Some("roman")) => Some("Noto Serif"),
        ("xlsx" | "pptx", _) => Some("Noto Sans"),
        _ => None,
    }
}

/// The fonts in `wanted` that are not loaded, and what each is drawn with, in
/// a document of `format`. `hints` holds the style the document gives each
/// font, lowercased, as [`family_hints`] reads it.
pub fn substitutes(
    wanted: &[String],
    format: &str,
    hints: &BTreeMap<String, String>,
    catalog: &Catalog,
) -> Vec<Substitute> {
    let have = loaded_names(&catalog.faces);
    wanted
        .iter()
        .filter(|name| !have.contains_key(&name.to_lowercase()))
        .map(|name| match catalog.rules.resolve(name, &have) {
            Some((drawn_with, metric, source)) => Substitute {
                family: name.clone(),
                drawn_with: Some(drawn_with),
                metric_compatible: metric,
                source: match source {
                    RuleSource::Image => SubstituteSource::Image,
                    RuleSource::Operator => SubstituteSource::Operator,
                },
            },
            None => {
                let hint = hints.get(&name.to_lowercase()).map(String::as_str);
                Substitute {
                    family: name.clone(),
                    drawn_with: fallback_family(format, hint)
                        .and_then(|fallback| have.get(&fallback.to_lowercase()).cloned()),
                    metric_compatible: false,
                    source: SubstituteSource::Fallback,
                }
            }
        })
        .collect()
}

/// The families in `wanted` that neither a loaded face nor a vouched-for
/// stand-in serves. Those render in some other font, which changes line breaks
/// and can change page breaks.
pub fn missing(wanted: &[String], catalog: &Catalog) -> Vec<String> {
    substitutes(wanted, "", &BTreeMap::new(), catalog)
        .into_iter()
        .filter(Substitute::is_missing)
        .map(|s| s.family)
        .collect()
}

/// The style a document gives each font it lists, lowercased by family:
/// `swiss`, `roman`, `modern`, `script`, `decorative` or `auto`. Word keeps it
/// in its font table, and Excel as a number in each font in its styles. Empty
/// for other formats, or a file that cannot be read.
pub fn family_hints(doc: &Document) -> BTreeMap<String, String> {
    let mut hints = BTreeMap::new();
    let ext = doc.extension();
    let (part, element, end, name_attr, hint_attr) = match ext.as_str() {
        "docx" => (
            "word/fontTable.xml",
            "<w:font ",
            "</w:font>",
            "w:name=\"",
            "<w:family w:val=\"",
        ),
        "xlsx" => (
            "xl/styles.xml",
            "<font>",
            "</font>",
            "<name val=\"",
            "<family val=\"",
        ),
        _ => return hints,
    };
    let Ok(mut archive) = zip::ZipArchive::new(std::io::Cursor::new(doc.bytes.as_ref())) else {
        return hints;
    };
    let Ok(file) = archive.by_name(part) else {
        return hints;
    };
    let mut xml = String::new();
    if file.take(MAX_PART).read_to_string(&mut xml).is_err() {
        return hints;
    }
    for chunk in xml.split(element).skip(1) {
        let body = chunk.split(end).next().unwrap_or(chunk);
        let value = |attr: &str| {
            let at = body.find(attr)? + attr.len();
            let end = body[at..].find('"')?;
            Some(
                body[at..at + end]
                    .replace("&apos;", "'")
                    .replace("&quot;", "\"")
                    .replace("&amp;", "&")
                    .trim()
                    .to_string(),
            )
        };
        let (Some(name), Some(hint)) = (value(name_attr), value(hint_attr)) else {
            continue;
        };
        // Excel numbers the same styles Word names.
        let hint = match hint.as_str() {
            "1" => "roman".to_string(),
            "2" => "swiss".to_string(),
            "3" => "modern".to_string(),
            "4" => "script".to_string(),
            "5" => "decorative".to_string(),
            other => other.to_ascii_lowercase(),
        };
        if !name.is_empty() {
            hints.insert(name.to_lowercase(), hint);
        }
    }
    hints
}

/// The fonts a parsed PDF names, from the `/BaseFont` of its font
/// dictionaries, without subset prefixes. Unlike [`pdf_font_names`] this sees
/// fonts inside compressed object streams, as HTML conversions write them.
pub fn font_names_of(doc: &lopdf::Document) -> Vec<String> {
    let mut names = BTreeSet::new();
    for object in doc.objects.values() {
        if names.len() >= MAX_NAMES {
            break;
        }
        let Ok(dict) = object.as_dict() else {
            continue;
        };
        let Ok(name) = dict.get(b"BaseFont").and_then(|n| n.as_name()) else {
            continue;
        };
        let Ok(name) = std::str::from_utf8(name) else {
            continue;
        };
        let name = match name.split_once('+') {
            Some((prefix, rest)) if prefix.len() == 6 => rest,
            _ => name,
        };
        if !name.is_empty() {
            names.insert(name.replace("#20", " "));
        }
    }
    names.into_iter().collect()
}

/// The fonts a PDF names, from `/BaseFont` entries, without subset prefixes,
/// by scanning its bytes without parsing it. Fonts inside compressed object
/// streams are not seen: [`font_names_of`] reads those. This is a diagnostic
/// for pagination differences, not an audit.
pub fn pdf_font_names(pdf: &[u8]) -> Vec<String> {
    const NEEDLE: &[u8] = b"/BaseFont";
    let mut names = BTreeSet::new();
    let mut i = 0;
    while i + NEEDLE.len() < pdf.len() && names.len() < MAX_NAMES {
        if &pdf[i..i + NEEDLE.len()] != NEEDLE {
            i += 1;
            continue;
        }
        i += NEEDLE.len();
        while pdf.get(i).is_some_and(|b| b.is_ascii_whitespace()) {
            i += 1;
        }
        if pdf.get(i) != Some(&b'/') {
            continue;
        }
        i += 1;
        let start = i;
        while pdf
            .get(i)
            .is_some_and(|b| b.is_ascii_graphic() && !b"/<>[]()".contains(b))
        {
            i += 1;
        }
        if let Ok(name) = std::str::from_utf8(&pdf[start..i]) {
            let name = match name.split_once('+') {
                Some((prefix, rest)) if prefix.len() == 6 => rest,
                _ => name,
            };
            if !name.is_empty() {
                names.insert(name.replace("#20", " "));
            }
        }
    }
    names.into_iter().collect()
}

/// Refuses a font that is not one, or too many, or too large.
pub fn check_uploads(fonts: &[(String, Vec<u8>)]) -> Result<()> {
    if fonts.len() > 8 {
        return Err(Error::InvalidRequest("at most 8 fonts per request".into()));
    }
    for (name, bytes) in fonts {
        if bytes.len() > 32 * 1024 * 1024 {
            return Err(Error::InvalidRequest(format!(
                "font '{name}' is over 32 MB"
            )));
        }
        if !is_font(bytes) {
            return Err(Error::InvalidRequest(format!(
                "'{name}' is not a TrueType or OpenType font"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(family: &str) -> FontInfo {
        FontInfo {
            id: None,
            family: family.into(),
            style: "normal".into(),
            weight: 400,
            file: "x.ttf".into(),
            mounted: false,
        }
    }

    #[test]
    fn names_come_out_of_pdfs_without_subset_prefixes() {
        let pdf = b"<</Type/Font/BaseFont/BAAAAA+Liberation#20Mono>> << /BaseFont /Helvetica >> /BaseFont/CCCCCC+Noto";
        assert_eq!(
            pdf_font_names(pdf),
            vec!["Helvetica", "Liberation Mono", "Noto"]
        );
        assert!(pdf_font_names(b"%PDF nothing here").is_empty());
    }

    /// A catalog of `faces` under the image's rules, and the operator's in `dir`.
    fn catalog(faces: &[&str], dir: Option<&Path>) -> Catalog {
        Catalog {
            faces: faces.iter().map(|f| face(f)).collect(),
            rules: Rules::load(dir),
            stand_ins: Vec::new(),
        }
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn metric_stand_ins_serve_microsoft_names() {
        let catalog = catalog(&["Liberation Sans", "Carlito"], None);
        let wanted = names(&["Arial", "Arial MT", "Calibri", "Comic Sans MS", "carlito"]);
        assert_eq!(missing(&wanted, &catalog), vec!["Comic Sans MS"]);
    }

    #[test]
    fn a_font_in_the_requests_library_counts_as_loaded() {
        let mut catalog = catalog(&["Noto Sans"], None);
        catalog.stand_ins = vec![StandIn {
            family: "Aptos".into(),
            faces: Vec::new(),
        }];
        let wanted = names(&["Aptos", "Brand Sans", "Maven Pro"]);
        let before = substitutes(&wanted, "docx", &BTreeMap::new(), &catalog);
        assert_eq!(before.len(), 3);
        let library = [LibraryFont {
            path: "/tmp/lib/0a1b.ttf".into(),
            faces: ["Aptos", "brand sans"]
                .iter()
                .map(|family| FontFace {
                    family: family.to_string(),
                    style: "normal".into(),
                    weight: 400,
                })
                .collect(),
        }];
        let with = catalog.with_library(&library);
        let found = substitutes(&wanted, "docx", &BTreeMap::new(), &with);
        let families: Vec<&str> = found.iter().map(|s| s.family.as_str()).collect();
        assert_eq!(families, ["Maven Pro"]);
        assert_eq!(missing(&wanted, &with), ["Maven Pro"]);
        assert!(with.stand_ins.is_empty(), "Aptos needs no stand-in now");
        assert_eq!(with.faces.len(), 3);
        assert_eq!(with.faces[2].file, "0a1b.ttf");
        // The catalog itself is unchanged.
        assert_eq!(catalog.faces.len(), 1);
    }

    #[test]
    fn style_stand_ins_name_the_face_but_still_count_as_missing() {
        // Serif CJK names fall back to Noto Sans CJK when the serif is absent,
        // as the rules say. None of these keep the original's widths.
        let catalog = catalog(
            &[
                "Noto Sans CJK SC",
                "Noto Sans",
                "Liberation Mono",
                "Noto Serif",
            ],
            None,
        );
        let wanted = names(&["SimSun", "Aptos", "Consolas", "Maven Pro"]);
        let found = substitutes(&wanted, "docx", &BTreeMap::new(), &catalog);
        let drawn: Vec<(&str, Option<&str>, SubstituteSource)> = found
            .iter()
            .map(|s| (s.family.as_str(), s.drawn_with.as_deref(), s.source))
            .collect();
        assert_eq!(
            drawn,
            vec![
                ("SimSun", Some("Noto Sans CJK SC"), SubstituteSource::Image),
                ("Aptos", Some("Noto Sans"), SubstituteSource::Image),
                ("Consolas", Some("Liberation Mono"), SubstituteSource::Image),
                ("Maven Pro", Some("Noto Serif"), SubstituteSource::Fallback),
            ]
        );
        assert!(found.iter().all(|s| !s.metric_compatible && s.is_missing()));
        assert_eq!(missing(&wanted, &catalog), wanted);
    }

    #[test]
    fn the_fallback_follows_the_style_the_document_gives() {
        let catalog = catalog(&["Noto Sans", "Noto Serif"], None);
        let wanted = names(&["Maven Pro", "Old Face"]);
        let hints: BTreeMap<String, String> =
            [("maven pro".to_string(), "swiss".to_string())].into();
        let found = substitutes(&wanted, "docx", &hints, &catalog);
        assert_eq!(found[0].drawn_with.as_deref(), Some("Noto Sans"));
        assert_eq!(found[1].drawn_with.as_deref(), Some("Noto Serif"));
        // Calc leans the other way: only a serif mark gets a serif face.
        let found = substitutes(&wanted, "xlsx", &hints, &catalog);
        assert_eq!(found[0].drawn_with.as_deref(), Some("Noto Sans"));
        assert_eq!(found[1].drawn_with.as_deref(), Some("Noto Sans"));
        let roman: BTreeMap<String, String> =
            [("old face".to_string(), "roman".to_string())].into();
        let found = substitutes(&wanted, "xlsx", &roman, &catalog);
        assert_eq!(found[1].drawn_with.as_deref(), Some("Noto Serif"));
        // Impress ignores the style; an unmeasured format claims nothing.
        let found = substitutes(&wanted, "pptx", &hints, &catalog);
        assert_eq!(found[1].drawn_with.as_deref(), Some("Noto Sans"));
        assert_eq!(
            substitutes(&wanted, "odt", &hints, &catalog)[0].drawn_with,
            None
        );
        // Without the image's fonts, nothing is claimed.
        let bare = substitutes(&wanted, "docx", &hints, &self::catalog(&[], None));
        assert_eq!(bare[0].drawn_with, None);
    }

    #[test]
    fn operator_rules_count_and_win_over_the_image() {
        let dir = tempfile::tempdir().unwrap();
        let rule = |from: &str, to: &str| {
            format!(
                "<?xml version=\"1.0\"?><fontconfig><!-- <alias><family>Ignored</family></alias> -->\
                 <alias binding=\"same\"><family>{from}</family><accept><family>{to}</family></accept></alias></fontconfig>"
            )
        };
        std::fs::write(dir.path().join("10-aptos.conf"), rule("Aptos", "Carlito")).unwrap();
        std::fs::write(
            dir.path().join("20-maven.conf"),
            rule("Maven Pro", "Noto Sans"),
        )
        .unwrap();
        std::fs::write(
            dir.path().join("stand-ins.conf"),
            rule("Trebuchet MS", "Carlito"),
        )
        .unwrap();
        std::fs::write(dir.path().join(".hidden.conf"), rule("Verdana", "Carlito")).unwrap();
        std::fs::create_dir(dir.path().join("10-a-directory.conf")).unwrap();
        let catalog = catalog(&["Carlito", "Noto Sans"], Some(dir.path()));
        assert_eq!(catalog.rules.ignored, vec!["stand-ins.conf"]);
        assert!(!catalog.rules.aliases.iter().any(|a| a.family == "Ignored"));
        let wanted = names(&["Aptos", "Maven Pro", "Trebuchet MS"]);
        let found = substitutes(&wanted, "docx", &BTreeMap::new(), &catalog);
        assert_eq!(
            found[0].drawn_with.as_deref(),
            Some("Carlito"),
            "over the image's Noto Sans"
        );
        assert_eq!(found[0].source, SubstituteSource::Operator);
        assert_eq!(found[1].source, SubstituteSource::Operator);
        assert_eq!(
            found[2].source,
            SubstituteSource::Image,
            "the skipped file does nothing"
        );
        assert_eq!(missing(&wanted, &catalog), vec!["Trebuchet MS"]);
    }

    #[test]
    fn fontconfig_metric_aliases_are_parsed() {
        // The shape of fontconfig's 30-metric-aliases.conf.
        let conf = r#"<fontconfig>
          <alias binding="same"><family>Courier</family><default><family>Liberation Mono</family></default></alias>
          <alias binding="same"><family>Helvetica</family><accept><family>Liberation Sans</family></accept></alias>
        </fontconfig>"#;
        let parsed = parse_aliases(conf);
        assert_eq!(
            parsed[0],
            ("Courier".to_string(), vec!["Liberation Mono".to_string()])
        );
        assert_eq!(parsed[1].0, "Helvetica");
        assert!(Rules::load(None).aliases.len() > 70);
    }

    #[test]
    fn aliases_are_followed_in_chains() {
        // The rules map Courier New to Liberation Mono; a chain through it
        // counts. A loop of aliases ends without a match.
        let rules = Rules {
            aliases: vec![
                Alias {
                    family: "Courier".into(),
                    stand_ins: vec!["Courier New".into()],
                    metric: true,
                    source: RuleSource::Image,
                },
                Alias {
                    family: "Courier New".into(),
                    stand_ins: vec!["Liberation Mono".into(), "Courier".into()],
                    metric: true,
                    source: RuleSource::Image,
                },
            ],
            ignored: Vec::new(),
        };
        let have: BTreeMap<String, String> =
            [("liberation mono".to_string(), "Liberation Mono".to_string())].into();
        assert_eq!(
            rules.resolve("Courier", &have).map(|r| r.0),
            Some("Liberation Mono".to_string())
        );
        assert_eq!(rules.resolve("no such face", &have), None);
        assert_eq!(
            rules.resolve("courier", &BTreeMap::new()),
            None,
            "a loop ends"
        );
    }

    #[test]
    fn hints_come_from_the_font_table_and_excel_styles() {
        use std::io::Write as _;
        let zip = |part: &str, xml: &str| {
            let mut out = std::io::Cursor::new(Vec::new());
            let mut zip = zip::ZipWriter::new(&mut out);
            zip.start_file(part, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(xml.as_bytes()).unwrap();
            zip.finish().unwrap();
            out.into_inner()
        };
        let docx = zip(
            "word/fontTable.xml",
            r#"<w:fonts><w:font w:name="Maven Pro"><w:panose1 w:val="0"/><w:family w:val="swiss"/></w:font><w:font w:name="Consolas"><w:family w:val="modern"/></w:font><w:font w:name="Bare"/></w:fonts>"#,
        );
        let hints = family_hints(&Document::new("a.docx", docx));
        assert_eq!(hints.get("maven pro").map(String::as_str), Some("swiss"));
        assert_eq!(hints.get("consolas").map(String::as_str), Some("modern"));
        assert!(!hints.contains_key("bare"));
        let xlsx = zip(
            "xl/styles.xml",
            r#"<fonts><font><sz val="11"/><name val="Old Face"/><family val="1"/></font><font><name val="Calibri"/><family val="2"/><scheme val="minor"/></font></fonts>"#,
        );
        let hints = family_hints(&Document::new("a.xlsx", xlsx));
        assert_eq!(hints.get("old face").map(String::as_str), Some("roman"));
        assert_eq!(hints.get("calibri").map(String::as_str), Some("swiss"));
        assert!(family_hints(&Document::new("a.txt", b"x".to_vec())).is_empty());
    }

    #[test]
    fn stand_ins_are_planned_for_families_that_are_not_loaded() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = scan(&CatalogDirs {
            fonts_dir: dir.path().to_path_buf(),
            ..Default::default()
        });
        let have = loaded_names(&catalog.faces);
        for stand_in in &catalog.stand_ins {
            let lower = stand_in.family.to_lowercase();
            assert!(!have.contains_key(&lower), "{} is loaded", stand_in.family);
            assert!(!GENERIC_FAMILIES.contains(&lower.as_str()));
            assert!(!stand_in.faces.is_empty());
        }
        let families: BTreeSet<String> = catalog
            .stand_ins
            .iter()
            .map(|s| s.family.to_lowercase())
            .collect();
        assert_eq!(families.len(), catalog.stand_ins.len(), "one per family");
    }

    #[test]
    fn the_directory_signature_follows_its_files() {
        let dir = tempfile::tempdir().unwrap();
        let empty = directory_signature(dir.path());
        assert_eq!(empty, directory_signature(dir.path()));
        std::fs::write(dir.path().join("a.ttf"), b"x").unwrap();
        assert_ne!(empty, directory_signature(dir.path()));
    }

    #[test]
    fn font_uploads_are_checked_by_content() {
        assert!(check_uploads(&[("a.ttf".into(), vec![0, 1, 0, 0, 9])]).is_ok());
        assert!(check_uploads(&[("a.otf".into(), b"OTTO....".to_vec())]).is_ok());
        assert!(check_uploads(&[("evil.ttf".into(), b"<?xml".to_vec())]).is_err());
        let many: Vec<_> = (0..9)
            .map(|i| (format!("{i}.ttf"), vec![0, 1, 0, 0]))
            .collect();
        assert!(check_uploads(&many).is_err());
    }

    #[test]
    fn collect_skips_theme_references_and_decodes_quotes() {
        let mut out = BTreeSet::new();
        collect(
            r#"<a:latin typeface="+mn-lt"/><a:latin typeface="Aptos"/><x svg:font-family="&apos;Liberation Serif&apos;"/>"#,
            "<a:latin typeface=\"",
            &mut out,
        );
        collect(
            r#"<x svg:font-family="&apos;Liberation Serif&apos;"/>"#,
            "svg:font-family=\"",
            &mut out,
        );
        assert_eq!(
            out.into_iter().collect::<Vec<_>>(),
            vec!["Aptos", "Liberation Serif"]
        );
    }
}
