use std::collections::BTreeMap;
use std::path::Path;

use bytes::Bytes;
use serde::{Deserialize, Serialize};

use crate::convert::ConvertOptions;
use crate::error::{Error, Result};
use crate::pdfops;

/// A file name a client gave, safe to write to a disk or a ZIP: the last path
/// segment, without control characters or what Windows gives a meaning. `fallback`
/// when nothing is left of it.
pub fn safe_file_name(name: &str, fallback: &str) -> String {
    let base: String = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(name)
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect();
    let base = base.trim();
    if base.is_empty() || base == "." || base == ".." {
        fallback.to_string()
    } else {
        base.to_string()
    }
}

/// A file in flight: its name decides its format.
#[derive(Debug, Clone)]
pub struct Document {
    pub name: String,
    pub bytes: Bytes,
}

impl Document {
    pub fn new(name: impl Into<String>, bytes: impl Into<Bytes>) -> Self {
        Self {
            name: name.into(),
            bytes: bytes.into(),
        }
    }

    /// Lower-case extension without the dot, or empty.
    pub fn extension(&self) -> String {
        Path::new(&self.name)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default()
    }

    /// The name with its extension swapped.
    pub fn with_extension(&self, ext: &str) -> String {
        let stem = Path::new(&self.name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("document");
        format!("{stem}.{ext}")
    }

    pub fn content_type(&self) -> &'static str {
        content_type_for(&self.extension())
    }
}

pub fn content_type_for(ext: &str) -> &'static str {
    match ext {
        "pdf" => "application/pdf",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "odt" => "application/vnd.oasis.opendocument.text",
        "ods" => "application/vnd.oasis.opendocument.spreadsheet",
        "odp" => "application/vnd.oasis.opendocument.presentation",
        "html" | "htm" => "text/html; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "md" => "text/markdown; charset=utf-8",
        "csv" => "text/csv; charset=utf-8",
        "json" => "application/json",
        "xml" => "application/xml",
        "svg" => "image/svg+xml",
        "zip" => "application/zip",
        "eml" => "message/rfc822",
        _ => "application/octet-stream",
    }
}

/// Output formats the convert step accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Pdf,
    Docx,
    Xlsx,
    Pptx,
    Odt,
    Ods,
    Odp,
    /// HTML with its images inside, as `data:` URIs.
    Html,
    Txt,
    /// An email: the HTML with its images as `cid:` parts, and a text part.
    Eml,
}

impl Format {
    pub fn parse(s: &str) -> Result<Self> {
        Ok(match s.trim().to_ascii_lowercase().as_str() {
            "pdf" => Format::Pdf,
            "docx" => Format::Docx,
            "xlsx" => Format::Xlsx,
            "pptx" => Format::Pptx,
            "odt" => Format::Odt,
            "ods" => Format::Ods,
            "odp" => Format::Odp,
            "html" => Format::Html,
            "txt" => Format::Txt,
            "eml" => Format::Eml,
            other => {
                return Err(Error::InvalidRequest(format!(
                    "unknown output format '{other}'"
                )));
            }
        })
    }

    pub fn extension(self) -> &'static str {
        match self {
            Format::Pdf => "pdf",
            Format::Docx => "docx",
            Format::Xlsx => "xlsx",
            Format::Pptx => "pptx",
            Format::Odt => "odt",
            Format::Ods => "ods",
            Format::Odp => "odp",
            Format::Html => "html",
            Format::Txt => "txt",
            Format::Eml => "eml",
        }
    }

    /// What LibreOffice exports for this format: an email starts as HTML.
    pub fn export_extension(self) -> &'static str {
        match self {
            Format::Eml => "html",
            other => other.extension(),
        }
    }

    /// HTML or an email, packed with the images LibreOffice writes beside it.
    pub fn packed(self) -> Option<crate::htmlpack::Packed> {
        match self {
            Format::Html => Some(crate::htmlpack::Packed::Html),
            Format::Eml => Some(crate::htmlpack::Packed::Eml),
            _ => None,
        }
    }
}

/// PDF/A conformance levels the service can export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PdfaLevel {
    #[serde(rename = "PDF/A-1b")]
    A1b,
    #[serde(rename = "PDF/A-2b")]
    A2b,
    #[serde(rename = "PDF/A-3b")]
    A3b,
    #[serde(rename = "PDF/A-2u")]
    A2u,
    #[serde(rename = "PDF/A-3u")]
    A3u,
    #[serde(rename = "PDF/A-4")]
    A4,
}

impl PdfaLevel {
    pub fn parse(s: &str) -> Result<Self> {
        Ok(match s.trim().to_ascii_uppercase().as_str() {
            "PDF/A-1B" | "1B" | "A-1B" => PdfaLevel::A1b,
            "PDF/A-2B" | "2B" | "A-2B" => PdfaLevel::A2b,
            "PDF/A-3B" | "3B" | "A-3B" => PdfaLevel::A3b,
            "PDF/A-2U" | "2U" | "A-2U" => PdfaLevel::A2u,
            "PDF/A-3U" | "3U" | "A-3U" => PdfaLevel::A3u,
            "PDF/A-4" | "4" | "A-4" => PdfaLevel::A4,
            other => {
                return Err(Error::InvalidRequest(format!(
                    "unknown PDF/A level '{other}'"
                )));
            }
        })
    }

    /// The level as the API names it, such as `PDF/A-3b`.
    pub fn name(self) -> &'static str {
        match self {
            PdfaLevel::A1b => "PDF/A-1b",
            PdfaLevel::A2b => "PDF/A-2b",
            PdfaLevel::A3b => "PDF/A-3b",
            PdfaLevel::A2u => "PDF/A-2u",
            PdfaLevel::A3u => "PDF/A-3u",
            PdfaLevel::A4 => "PDF/A-4",
        }
    }

    /// The part of ISO 19005 the level belongs to.
    pub fn part(self) -> u8 {
        match self {
            PdfaLevel::A1b => 1,
            PdfaLevel::A2b | PdfaLevel::A2u => 2,
            PdfaLevel::A3b | PdfaLevel::A3u => 3,
            PdfaLevel::A4 => 4,
        }
    }

    /// True for the "u" levels, whose text must all map to Unicode.
    pub fn is_unicode(self) -> bool {
        matches!(self, PdfaLevel::A2u | PdfaLevel::A3u)
    }

    /// LibreOffice's `SelectPdfVersion` value. LibreOffice has no "u"
    /// levels: it exports them as "b", which the service then checks and
    /// declares as "u".
    pub fn libreoffice_version(self) -> u32 {
        u32::from(self.part())
    }
}

/// The parts of ISO 14289 (PDF/UA) the service can export.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PdfuaLevel {
    /// PDF/UA-1, on PDF 1.7.
    #[default]
    #[serde(rename = "PDF/UA-1")]
    Ua1,
    /// PDF/UA-2, on PDF 2.0.
    #[serde(rename = "PDF/UA-2")]
    Ua2,
}

impl PdfuaLevel {
    /// `true` and `1` mean PDF/UA-1, as they always have; `false`, `0` and
    /// an empty value mean none.
    pub fn parse(s: &str) -> Result<Option<Self>> {
        Ok(match s.trim().to_ascii_uppercase().as_str() {
            "" | "FALSE" | "0" | "NO" => None,
            "TRUE" | "1" | "YES" | "PDF/UA" | "PDF/UA-1" | "UA-1" | "UA1" => Some(PdfuaLevel::Ua1),
            "PDF/UA-2" | "UA-2" | "UA2" | "2" => Some(PdfuaLevel::Ua2),
            other => {
                return Err(Error::InvalidRequest(format!(
                    "unknown PDF/UA level '{other}'; send true, PDF/UA-1 or PDF/UA-2"
                )));
            }
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            PdfuaLevel::Ua1 => "PDF/UA-1",
            PdfuaLevel::Ua2 => "PDF/UA-2",
        }
    }
}

/// One stage of a pipeline, in the order the client lists them.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Convert with LibreOffice, using the request's conversion options.
    Convert {
        to: Format,
    },
    /// Export as PDF/A at the given level. Implies a conversion.
    Pdfa {
        level: PdfaLevel,
    },
    /// Export as PDF/UA. Implies a conversion.
    Pdfua,
    /// Merge the extra documents of the request after the main one, or
    /// every document in flight when a split came before.
    Merge,
    /// Split into several documents; every later step runs on each.
    Split {
        mode: pdfops::SplitMode,
    },
    /// Text, an image or a PDF under the page content.
    Watermark {
        overlay: pdfops::Overlay,
    },
    /// Text, an image or a PDF over the page content.
    Stamp {
        overlay: pdfops::Overlay,
    },
    /// Lay every page over the matching page of this PDF, as
    /// `/v1/pdf/overlay` does: the base underneath, such as letterhead or a
    /// pre-printed form. Extra pages of either are kept.
    Underlay {
        base: Vec<u8>,
        name: String,
    },
    Rotate {
        rotation: pdfops::Rotation,
        pages: String,
    },
    Flatten,
    Optimize,
    /// Replace the outline.
    Bookmarks {
        bookmarks: Vec<pdfops::Bookmark>,
    },
    /// Write document metadata.
    Metadata {
        metadata: pdfops::Metadata,
    },
    /// Attach files.
    Embed {
        files: Vec<pdfops::Attachment>,
    },
    /// Embed Factur-X invoice XML.
    Facturx {
        xml: Vec<u8>,
        profile: pdfops::FacturxProfile,
    },
    /// Put the PDF into a UBL invoice or credit note, which becomes the
    /// result. Only `sign` may follow it.
    Ubl {
        xml: Vec<u8>,
    },
    /// Embed Order-X order XML.
    Orderx {
        xml: Vec<u8>,
        profile: pdfops::OrderxProfile,
        kind: pdfops::OrderxKind,
    },
    /// Encrypt with a user and owner password.
    Encrypt {
        user_password: String,
        owner_password: String,
    },
    /// Sign cryptographically with the service's key. Always the last step,
    /// and never with `encrypt`.
    Sign {
        options: pdfops::sign::SignOptions,
    },
}

impl Step {
    pub fn name(&self) -> &'static str {
        match self {
            Step::Convert { .. } => "convert",
            Step::Pdfa { .. } => "pdfa",
            Step::Pdfua => "pdfua",
            Step::Merge => "merge",
            Step::Split { .. } => "split",
            Step::Watermark { .. } => "watermark",
            Step::Stamp { .. } => "stamp",
            Step::Underlay { .. } => "underlay",
            Step::Rotate { .. } => "rotate",
            Step::Flatten => "flatten",
            Step::Optimize => "optimize",
            Step::Bookmarks { .. } => "bookmarks",
            Step::Metadata { .. } => "metadata",
            Step::Embed { .. } => "embed",
            Step::Facturx { .. } => "factur-x",
            Step::Orderx { .. } => "order-x",
            Step::Ubl { .. } => "ubl",
            Step::Encrypt { .. } => "encrypt",
            Step::Sign { .. } => "sign",
        }
    }
}

/// Everything a render needs. The server builds this from a multipart form;
/// the CLI from its arguments.
#[derive(Debug, Clone)]
pub struct RenderRequest {
    /// The template, or a document to convert when there is no templating.
    pub template: Document,
    /// Further documents, used by `merge`.
    pub extra: Vec<Document>,
    /// The data the template sees as its root.
    pub data: serde_json::Value,
    /// Request-level context, visible as `ctx`.
    pub ctx: serde_json::Value,
    /// Steps to run after templating, in order.
    pub steps: Vec<Step>,
    /// LibreOffice options for every conversion step.
    pub convert_options: ConvertOptions,
    /// File name for the result, without extension. Defaults to the
    /// template's stem.
    pub output_name: Option<String>,
    /// Run the template stage. Off for plain conversions and PDF
    /// operations, whose inputs are documents, not templates.
    pub templating: bool,
    /// Choices for the template stage, such as printing undefined values as
    /// nothing.
    pub render_options: rusticdoc_template::RenderOptions,
}

impl RenderRequest {
    pub fn new(template: Document) -> Self {
        Self {
            template,
            extra: Vec::new(),
            data: serde_json::Value::Object(Default::default()),
            ctx: serde_json::Value::Object(Default::default()),
            steps: Vec::new(),
            convert_options: ConvertOptions::default(),
            output_name: None,
            templating: true,
            render_options: Default::default(),
        }
    }
}

/// The finished file.
#[derive(Debug, Clone)]
pub struct Output {
    pub name: String,
    pub content_type: &'static str,
    pub bytes: Bytes,
    /// Milliseconds per stage, for logs and metrics.
    pub timings: Vec<(String, u128)>,
}

/// Several documents as one ZIP, deflated. Entry names are made safe here, so no
/// caller can write `../` into an archive, and kept apart when that makes two the
/// same.
pub fn zip_documents(name: &str, docs: &[Document]) -> Result<Document> {
    use std::io::Write as _;
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        let mut taken = std::collections::HashSet::new();
        for doc in docs {
            let safe = safe_file_name(&doc.name, "document");
            let mut entry = safe.clone();
            let mut next = 2;
            while !taken.insert(entry.clone()) {
                let (stem, ext) = match safe.rfind('.') {
                    Some(at) if at > 0 => safe.split_at(at),
                    _ => (safe.as_str(), ""),
                };
                entry = format!("{stem} ({next}){ext}");
                next += 1;
            }
            zw.start_file(entry, opts)?;
            zw.write_all(&doc.bytes)?;
        }
        zw.finish()?;
    }
    let name = safe_file_name(name, "documents");
    Ok(Document::new(format!("{name}.zip"), buf.into_inner()))
}

/// As [`zip_documents`], off the async threads and behind the blocking permits.
pub async fn zip_off_thread(
    name: &str,
    docs: Vec<Document>,
    timeout: std::time::Duration,
) -> Result<Document> {
    let name = name.to_string();
    pdfops::blocking(timeout, move |_| zip_documents(&name, &docs)).await
}

/// The most files a ZIP may hold for [`zip_page_counts`] to count them.
pub const MAX_COUNTED_FILES: usize = 1000;
/// The largest PDF in a ZIP whose pages are counted, as for a PDF on its own.
const MAX_COUNTED_PDF_BYTES: u64 = 32 * 1024 * 1024;
/// The largest UBL document whose PDF is counted: room for a 32 MB PDF in
/// base64, and the invoice around it.
pub const MAX_COUNTED_XML_BYTES: u64 = 48 * 1024 * 1024;

/// How many pages each file in `zip` has, in the order the archive lists its
/// files: 0 for a file that is not a PDF, or is a PDF larger than 32 MB or
/// that cannot be read. A `.xml` file that is a UBL invoice or credit note
/// has the pages of the PDFs it carries, as [`crate::ubl::page_count`] counts
/// them, and other XML is a 0. For a caller that meters by length and is
/// sent several files at once.
///
/// An error when the archive cannot be read, holds more than
/// [`MAX_COUNTED_FILES`] files, or the time runs out: a list with a count
/// missing would put every count after it against the wrong file. An error
/// too for an XML file over 48 MB, or a UBL invoice whose PDFs can't all be
/// counted: a 0 there would let pages through uncounted.
pub fn zip_page_counts(zip: &Document, deadline: &pdfops::Deadline) -> Result<Vec<u32>> {
    use std::io::Read as _;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip.bytes.as_ref()))?;
    if archive.len() > MAX_COUNTED_FILES {
        return Err(Error::InvalidRequest(format!(
            "the ZIP has more than {MAX_COUNTED_FILES} files"
        )));
    }
    let mut counts = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        deadline.check()?;
        let mut entry = archive.by_index(index)?;
        let name = entry.name()?.to_string();
        let lower = name.to_ascii_lowercase();
        let (pdf, xml) = (lower.ends_with(".pdf"), lower.ends_with(".xml"));
        if !(pdf || xml) || entry.is_dir() {
            counts.push(0);
            continue;
        }
        let limit = if xml {
            MAX_COUNTED_XML_BYTES
        } else {
            MAX_COUNTED_PDF_BYTES
        };
        // The size is the archive's word; what is read is bounded all the same.
        let mut bytes = Vec::new();
        let read = if entry.size() > limit {
            None
        } else {
            entry.by_ref().take(limit + 1).read_to_end(&mut bytes).ok()
        };
        let whole = read.is_some() && bytes.len() as u64 <= limit;
        if xml {
            if !whole {
                return Err(Error::InvalidRequest(format!(
                    "'{name}' in the ZIP is XML that can't be read within {} MB to count its pages",
                    MAX_COUNTED_XML_BYTES / (1024 * 1024)
                )));
            }
            counts.push(crate::ubl::page_count(&bytes, deadline)?.unwrap_or(0));
        } else if whole {
            counts.push(pdfops::page_count(&Document::new(name, bytes)).unwrap_or(0));
        } else {
            counts.push(0);
        }
    }
    Ok(counts)
}

/// As [`zip_page_counts`], off the async threads and behind the blocking permits.
pub async fn zip_page_counts_off_thread(
    zip: &Document,
    timeout: std::time::Duration,
) -> Result<Vec<u32>> {
    let zip = zip.clone();
    pdfops::blocking(timeout, move |deadline| zip_page_counts(&zip, &deadline)).await
}

impl From<zip::result::ZipError> for Error {
    fn from(e: zip::result::ZipError) -> Self {
        Error::Engine {
            engine: "zip",
            message: e.to_string(),
        }
    }
}

/// Parses the form's `steps` field: a comma-separated list, each item a step
/// name whose parameters come from the other form fields.
pub fn parse_steps(list: &str, fields: &BTreeMap<String, String>) -> Result<Vec<Step>> {
    let mut steps = Vec::new();
    for raw in list.split(',') {
        let name = raw.trim().to_ascii_lowercase();
        if name.is_empty() {
            continue;
        }
        let step = match name.as_str() {
            "convert" => Step::Convert {
                to: Format::parse(fields.get("to").map(String::as_str).unwrap_or("pdf"))?,
            },
            "pdfa" => Step::Pdfa {
                level: PdfaLevel::parse(
                    fields.get("pdfa").map(String::as_str).unwrap_or("PDF/A-2b"),
                )?,
            },
            "pdfua" => Step::Pdfua,
            "metadata" => {
                let raw = fields.get("metadata").ok_or_else(|| {
                    Error::InvalidRequest("step 'metadata' needs a 'metadata' JSON object".into())
                })?;
                let map: serde_json::Map<String, serde_json::Value> = serde_json::from_str(raw)
                    .map_err(|e| {
                        Error::InvalidRequest(format!("'metadata' is not a JSON object: {e}"))
                    })?;
                Step::Metadata {
                    metadata: map.into_iter().collect(),
                }
            }
            "encrypt" => {
                let user = fields.get("userPassword").cloned().unwrap_or_default();
                let owner = fields
                    .get("ownerPassword")
                    .cloned()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| user.clone());
                if owner.is_empty() {
                    return Err(Error::InvalidRequest(
                        "step 'encrypt' needs 'userPassword' or 'ownerPassword'".into(),
                    ));
                }
                Step::Encrypt {
                    user_password: user,
                    owner_password: owner,
                }
            }
            "sign" => Step::Sign {
                options: pdfops::sign::SignOptions::from_fields(&|name| fields.get(name).cloned())?,
            },
            "merge" => Step::Merge,
            "flatten" => Step::Flatten,
            "optimize" => Step::Optimize,
            "rotate" => Step::Rotate {
                rotation: pdfops::Rotation::parse(
                    fields
                        .get("rotateAngle")
                        .map(String::as_str)
                        .unwrap_or("90"),
                )?,
                pages: fields.get("rotatePages").cloned().unwrap_or_default(),
            },
            "split" => {
                let span = fields.get("splitSpan").cloned().unwrap_or_default();
                if span.is_empty() {
                    return Err(Error::InvalidRequest(
                        "step 'split' needs 'splitSpan'".into(),
                    ));
                }
                let mode = match fields
                    .get("splitMode")
                    .map(String::as_str)
                    .unwrap_or("pages")
                {
                    "pages" => pdfops::SplitMode::Pages {
                        ranges: span,
                        unify: matches!(
                            fields
                                .get("splitUnify")
                                .map(|s| s.trim().to_ascii_lowercase())
                                .as_deref(),
                            Some("true" | "1" | "yes")
                        ),
                    },
                    "intervals" => pdfops::SplitMode::Intervals {
                        span: span.parse().map_err(|_| {
                            Error::InvalidRequest(
                                "'splitSpan' must be a page count for intervals".into(),
                            )
                        })?,
                    },
                    other => {
                        return Err(Error::InvalidRequest(format!(
                            "'splitMode' must be pages or intervals, not '{other}'"
                        )));
                    }
                };
                Step::Split { mode }
            }
            "bookmarks" => {
                let raw = fields.get("bookmarks").ok_or_else(|| {
                    Error::InvalidRequest("step 'bookmarks' needs a 'bookmarks' JSON array".into())
                })?;
                Step::Bookmarks {
                    bookmarks: serde_json::from_str(raw).map_err(|e| {
                        Error::InvalidRequest(format!("'bookmarks' is not valid: {e}"))
                    })?,
                }
            }
            other => {
                return Err(Error::InvalidRequest(format!(
                    "unknown step '{other}'; file-carrying steps (watermark, stamp, underlay, embed, factur-x) take their own fields"
                )));
            }
        };
        steps.push(step);
    }
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zip_counts_the_pages_of_each_file_in_its_own_order() {
        use crate::pdfops::fixtures;
        let deadline = pdfops::Deadline::new(std::time::Duration::from_secs(30));
        let zip = zip_documents(
            "out",
            &[
                Document::new("b.pdf", fixtures::pages(3)),
                Document::new("notes.txt", b"three pages, it says".to_vec()),
                Document::new("a.PDF", fixtures::pages(12)),
                // Named a PDF and not one: no pages, and the list keeps its place.
                Document::new("broken.pdf", b"%PDF-1.7 and nothing else".to_vec()),
                Document::new("last.pdf", fixtures::pages(1)),
            ],
        )
        .unwrap();
        assert_eq!(zip_page_counts(&zip, &deadline).unwrap(), [3, 0, 12, 0, 1]);

        // Not an archive, too many files, or out of time: no list, never a short one.
        let not_zip = Document::new("x.zip", b"not a zip".to_vec());
        assert!(zip_page_counts(&not_zip, &deadline).is_err());
        let many: Vec<Document> = (0..=MAX_COUNTED_FILES)
            .map(|i| Document::new(format!("{i}.txt"), b"x".to_vec()))
            .collect();
        let many = zip_documents("many", &many).unwrap();
        assert!(zip_page_counts(&many, &deadline).is_err());
        let late = pdfops::Deadline::new(std::time::Duration::ZERO);
        assert!(matches!(
            zip_page_counts(&zip, &late),
            Err(Error::Timeout(_))
        ));
    }

    #[test]
    fn steps_parse_in_order_with_their_fields() {
        let mut f = BTreeMap::new();
        f.insert("pdfa".to_string(), "PDF/A-3b".to_string());
        f.insert(
            "metadata".to_string(),
            r#"{"Title":"Invoice","Pages":3}"#.to_string(),
        );
        f.insert("ownerPassword".to_string(), "o".to_string());
        let steps = parse_steps("convert, pdfa,metadata,encrypt", &f).unwrap();
        assert_eq!(steps.len(), 4);
        assert_eq!(steps[0], Step::Convert { to: Format::Pdf });
        assert_eq!(
            steps[1],
            Step::Pdfa {
                level: PdfaLevel::A3b
            }
        );
        match &steps[2] {
            Step::Metadata { metadata } => {
                assert_eq!(metadata["Title"], "Invoice");
                assert_eq!(metadata["Pages"], 3);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(steps[3].name(), "encrypt");
    }

    #[test]
    fn unknown_step_is_a_client_error() {
        let err = parse_steps("convert,teleport", &BTreeMap::new()).unwrap_err();
        assert!(err.is_client_error());
        assert!(err.to_string().contains("teleport"));
    }

    #[test]
    fn file_names_lose_what_could_steer_them() {
        assert_eq!(safe_file_name("../../etc/passwd", "x"), "passwd");
        assert_eq!(safe_file_name("C:\\Temp\\a.pdf", "x"), "a.pdf");
        assert_eq!(safe_file_name("C:evil", "x"), "Cevil");
        assert_eq!(safe_file_name("a\nb\u{7}.pdf", "x"), "ab.pdf");
        assert_eq!(safe_file_name("..", "x"), "x");
        assert_eq!(safe_file_name(" / ", "x"), "x");
    }

    #[test]
    fn zip_entries_are_safe_and_distinct() {
        let docs = [
            Document::new("../../a.pdf", b"1".to_vec()),
            Document::new("x/a.pdf", b"2".to_vec()),
            Document::new("/etc/cron.d/evil", b"3".to_vec()),
        ];
        let out = zip_documents("../../up", &docs).unwrap();
        assert_eq!(out.name, "up.zip");
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(out.bytes.to_vec())).unwrap();
        let names: Vec<String> = (0..zip.len())
            .map(|i| zip.by_index(i).unwrap().name().unwrap().to_string())
            .collect();
        assert_eq!(names, ["a.pdf", "a (2).pdf", "evil"]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn zipping_leaves_the_async_thread_free() {
        // On one thread, a ticker only ticks if the zip runs elsewhere.
        let ticks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counter = ticks.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        });
        let mut noise = vec![0u8; 8 << 20];
        let mut state = 88172645463325252u64;
        for byte in noise.iter_mut() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *byte = state as u8;
        }
        let docs = vec![Document::new("a.bin", noise)];
        zip_off_thread("z", docs, std::time::Duration::from_secs(60))
            .await
            .unwrap();
        assert!(ticks.load(std::sync::atomic::Ordering::Relaxed) > 2);
    }

    #[test]
    fn document_names() {
        let d = Document::new("Report.DOCX", Bytes::new());
        assert_eq!(d.extension(), "docx");
        assert_eq!(d.with_extension("pdf"), "Report.pdf");
        assert!(d.content_type().contains("wordprocessingml"));
    }
}
