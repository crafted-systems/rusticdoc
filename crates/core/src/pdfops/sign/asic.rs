//! ASiC-E containers (ETSI EN 319 162-1): a ZIP of files, with a detached
//! XAdES signature over them in `META-INF/signatures001.xml`.

use std::io::Write as _;

use crate::error::{Error, Result};
use crate::job::Document;

pub const MIMETYPE: &str = "application/vnd.etsi.asic-e+zip";
const ASIC_NS: &str = "http://uri.etsi.org/02918/v1.2.1#";

/// Most files one container holds.
pub const MAX_FILES: usize = 100;

fn invalid(message: impl Into<String>) -> Error {
    Error::InvalidRequest(message.into())
}

/// Refuses names a container cannot hold as given: they would land in a
/// folder, clash with the container's own entries, or with each other.
pub(super) fn check_files(docs: &[Document]) -> Result<()> {
    if docs.is_empty() {
        return Err(invalid("an ASiC-E container needs at least one file"));
    }
    if docs.len() > MAX_FILES {
        return Err(invalid(format!(
            "an ASiC-E container here holds at most {MAX_FILES} files, not {}",
            docs.len()
        )));
    }
    let mut seen = std::collections::HashSet::new();
    for doc in docs {
        let name = doc.name.as_str();
        let bad = name.is_empty()
            || name.contains(['/', '\\'])
            || name.chars().any(char::is_control)
            || name == "mimetype"
            || name.eq_ignore_ascii_case("META-INF")
            || name == "."
            || name == "..";
        if bad {
            return Err(invalid(format!(
                "'{name}' cannot be a file of an ASiC-E container; send plain file names"
            )));
        }
        if !seen.insert(name.to_string()) {
            return Err(invalid(format!(
                "two files are named '{name}'; each file of a container needs its own name"
            )));
        }
    }
    Ok(())
}

/// `META-INF/signatures001.xml`, holding the signature element.
pub(super) fn signatures_xml(signature: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<asic:XAdESSignatures xmlns:asic=\"{ASIC_NS}\">{signature}</asic:XAdESSignatures>"
    )
}

/// `META-INF/manifest.xml`, naming each file and its media type.
fn manifest(docs: &[Document]) -> String {
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.2\">\n<manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{MIMETYPE}\"/>\n"
    );
    for doc in docs {
        out.push_str(&format!(
            "<manifest:file-entry manifest:full-path=\"{}\" manifest:media-type=\"{}\"/>\n",
            quick_xml::escape::escape(doc.name.as_str()),
            doc.content_type()
        ));
    }
    out.push_str("</manifest:manifest>\n");
    out
}

/// The container: `mimetype` first and stored, as readers look for it at a
/// fixed offset, then the files, the manifest and the signature.
pub(super) fn container(docs: &[Document], signatures: &str) -> Result<Vec<u8>> {
    let failed = |e: &dyn std::fmt::Display| Error::Engine {
        engine: "asic",
        message: e.to_string(),
    };
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut buf);
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        let deflated = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        zip.start_file("mimetype", stored).map_err(|e| failed(&e))?;
        zip.write_all(MIMETYPE.as_bytes()).map_err(|e| failed(&e))?;
        for doc in docs {
            zip.start_file(doc.name.as_str(), deflated)
                .map_err(|e| failed(&e))?;
            zip.write_all(&doc.bytes).map_err(|e| failed(&e))?;
        }
        zip.start_file("META-INF/manifest.xml", deflated)
            .map_err(|e| failed(&e))?;
        zip.write_all(manifest(docs).as_bytes())
            .map_err(|e| failed(&e))?;
        zip.start_file("META-INF/signatures001.xml", deflated)
            .map_err(|e| failed(&e))?;
        zip.write_all(signatures.as_bytes())
            .map_err(|e| failed(&e))?;
        zip.finish().map_err(|e| failed(&e))?;
    }
    Ok(buf.into_inner())
}
