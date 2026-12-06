//! Exclusive XML Canonicalization 1.0, without comments
//! (<https://www.w3.org/TR/xml-exc-c14n/>), the form XML signatures digest.
//!
//! The input is a whole document in UTF-8. A DOCTYPE is refused: without one
//! the only entities are the five predefined ones and character references,
//! so nothing is fetched or expanded past what the document holds.

use std::collections::BTreeMap;

use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};

use crate::error::{Error, Result};

const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

fn invalid(message: impl Into<String>) -> Error {
    Error::InvalidRequest(message.into())
}

/// One open element: the namespaces in scope, and those the output has
/// declared on it or above it.
struct Frame {
    in_scope: BTreeMap<String, String>,
    rendered: BTreeMap<String, String>,
    name: String,
}

/// The canonical form of `xml`.
pub fn canonicalize(xml: &[u8]) -> Result<Vec<u8>> {
    let text = std::str::from_utf8(xml.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(xml))
        .map_err(|_| invalid("the XML is not UTF-8"))?;
    let mut reader = Reader::from_str(text);
    reader.config_mut().check_end_names = true;
    let mut out = String::with_capacity(text.len());
    let mut stack: Vec<Frame> = Vec::new();
    let mut seen_root = false;
    loop {
        let event = reader
            .read_event()
            .map_err(|e| invalid(format!("the XML is not well-formed: {e}")))?;
        match event {
            Event::DocType(_) => {
                return Err(invalid("the XML has a DOCTYPE, which is not accepted here"));
            }
            Event::Decl(decl) => {
                if let Some(Ok(encoding)) = decl.encoding() {
                    let encoding = encoding.to_ascii_uppercase();
                    if encoding != "UTF-8" && encoding != "UTF8" {
                        return Err(invalid(format!(
                            "the XML is declared as {encoding}; send it in UTF-8"
                        )));
                    }
                }
            }
            Event::Start(ref e) | Event::Empty(ref e) => {
                if stack.is_empty() && seen_root {
                    return Err(invalid("the XML has more than one root element"));
                }
                seen_root = true;
                let empty = matches!(event, Event::Empty(_));
                let name = e.name();
                let qname = name.into_inner().to_string();
                let (prefix, _) = split(&qname);
                let parent = stack.last();
                let mut in_scope = parent.map(|f| f.in_scope.clone()).unwrap_or_default();
                let rendered_above = parent.map(|f| f.rendered.clone()).unwrap_or_default();
                let mut attributes: Vec<(String, String, String, String)> = Vec::new();
                for attr in e.attributes() {
                    let attr =
                        attr.map_err(|e| invalid(format!("the XML is not well-formed: {e}")))?;
                    let key = attr.key.into_inner().to_string();
                    let value = attr
                        .normalized_value(XmlVersion::Implicit1_0)
                        .map_err(|e| invalid(format!("an attribute of <{qname}>: {e}")))?
                        .into_owned();
                    if key == "xmlns" {
                        in_scope.insert(String::new(), value);
                    } else if let Some(declared) = key.strip_prefix("xmlns:") {
                        if value.is_empty() {
                            return Err(invalid(format!(
                                "<{qname}> undeclares the prefix '{declared}', which XML 1.0 forbids"
                            )));
                        }
                        in_scope.insert(declared.to_string(), value);
                    } else {
                        attributes.push((key, value, String::new(), String::new()));
                    }
                }
                // Each attribute's namespace and local name, which order them.
                for (key, _, ns, local) in &mut attributes {
                    let (p, l) = split(key);
                    *local = l.to_string();
                    *ns = match p {
                        None => String::new(),
                        Some("xml") => XML_NS.to_string(),
                        Some(p) => in_scope.get(p).cloned().ok_or_else(|| {
                            invalid(format!("the prefix '{p}' of '{key}' is not declared"))
                        })?,
                    };
                }
                attributes.sort_by(|a, b| (&a.2, &a.3).cmp(&(&b.2, &b.3)));

                // The namespaces this element visibly uses.
                let mut used: Vec<String> = vec![prefix.unwrap_or("").to_string()];
                for (key, ..) in &attributes {
                    if let (Some(p), _) = split(key)
                        && p != "xml"
                    {
                        used.push(p.to_string());
                    }
                }
                used.sort();
                used.dedup();
                let mut rendered = rendered_above.clone();
                let mut declarations = Vec::new();
                for p in used {
                    let uri = match in_scope.get(&p) {
                        Some(uri) => uri.clone(),
                        None if p.is_empty() => String::new(),
                        None => {
                            return Err(invalid(format!(
                                "the prefix '{p}' of <{qname}> is not declared"
                            )));
                        }
                    };
                    let above = rendered_above.get(&p).map(String::as_str).unwrap_or("");
                    let differs = if p.is_empty() {
                        above != uri
                    } else {
                        rendered_above.get(&p) != Some(&uri)
                    };
                    if differs {
                        declarations.push((p.clone(), uri.clone()));
                        rendered.insert(p, uri);
                    }
                }

                out.push('<');
                out.push_str(&qname);
                for (p, uri) in &declarations {
                    if p.is_empty() {
                        out.push_str(" xmlns=\"");
                    } else {
                        out.push_str(" xmlns:");
                        out.push_str(p);
                        out.push_str("=\"");
                    }
                    escape_attribute(&mut out, uri);
                    out.push('"');
                }
                for (key, value, ..) in &attributes {
                    out.push(' ');
                    out.push_str(key);
                    out.push_str("=\"");
                    escape_attribute(&mut out, value);
                    out.push('"');
                }
                out.push('>');
                if empty {
                    out.push_str("</");
                    out.push_str(&qname);
                    out.push('>');
                } else {
                    stack.push(Frame {
                        in_scope,
                        rendered,
                        name: qname,
                    });
                }
            }
            Event::End(_) => {
                let frame = stack
                    .pop()
                    .ok_or_else(|| invalid("the XML closes an element it never opened"))?;
                out.push_str("</");
                out.push_str(&frame.name);
                out.push('>');
            }
            Event::Text(t) => {
                if !stack.is_empty() {
                    escape_text(&mut out, &t.xml10_content());
                } else if !t.trim().is_empty() {
                    return Err(invalid("the XML has text outside its root element"));
                }
            }
            Event::CData(t) => {
                if stack.is_empty() {
                    return Err(invalid("the XML has CDATA outside its root element"));
                }
                escape_text(&mut out, &t.xml10_content());
            }
            Event::GeneralRef(r) => {
                if stack.is_empty() {
                    return Err(invalid("the XML has a reference outside its root element"));
                }
                let c = match r.resolve_char_ref() {
                    Ok(Some(c)) => c,
                    _ => match &*r {
                        "amp" => '&',
                        "lt" => '<',
                        "gt" => '>',
                        "quot" => '"',
                        "apos" => '\'',
                        other => {
                            return Err(invalid(format!(
                                "the XML refers to the entity '&{other};', which is not declared"
                            )));
                        }
                    },
                };
                escape_text(&mut out, c.encode_utf8(&mut [0; 4]));
            }
            Event::PI(pi) => {
                let after_root = stack.is_empty() && seen_root;
                if after_root {
                    out.push('\n');
                }
                out.push_str("<?");
                out.push_str(pi.target());
                let data = pi.content().trim_start();
                if !data.is_empty() {
                    out.push(' ');
                    out.push_str(&data.replace("\r\n", "\n").replace('\r', "\n"));
                }
                out.push_str("?>");
                if stack.is_empty() && !seen_root {
                    out.push('\n');
                }
            }
            Event::Comment(_) => {}
            Event::Eof => break,
        }
    }
    if !stack.is_empty() {
        return Err(invalid("the XML ends before its root element closes"));
    }
    if !seen_root {
        return Err(invalid("the XML has no root element"));
    }
    Ok(out.into_bytes())
}

/// `(prefix, local name)` of a qualified name.
fn split(qname: &str) -> (Option<&str>, &str) {
    match qname.split_once(':') {
        Some((p, l)) => (Some(p), l),
        None => (None, qname),
    }
}

fn escape_text(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' => out.push_str("&#xD;"),
            c => out.push(c),
        }
    }
}

fn escape_attribute(out: &mut String, value: &str) {
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push_str("&#x9;"),
            '\n' => out.push_str("&#xA;"),
            '\r' => out.push_str("&#xD;"),
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c14n(xml: &str) -> String {
        String::from_utf8(canonicalize(xml.as_bytes()).unwrap()).unwrap()
    }

    #[test]
    fn the_declaration_comments_and_outer_space_go_and_empty_elements_open() {
        let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- c -->\n<?pi  data ?>\n<a  b = 'x' ><e/><!-- c --><f>t</f></a>\n<?after?>\n";
        assert_eq!(
            c14n(xml),
            "<?pi data ?>\n<a b=\"x\"><e></e><f>t</f></a>\n<?after?>"
        );
    }

    #[test]
    fn text_and_attributes_are_escaped_as_the_spec_says() {
        let xml = "<a x=\"&lt;&amp;&quot;&#9;&#10;&#13;'\" y=\"a\r\nb\tc\">&lt;&gt;&amp;&#13;\r\n&#x41;<![CDATA[<b>&]]>'\"</a>";
        assert_eq!(
            c14n(xml),
            "<a x=\"&lt;&amp;&quot;&#x9;&#xA;&#xD;'\" y=\"a b c\">&lt;&gt;&amp;&#xD;\nA&lt;b&gt;&amp;'\"</a>"
        );
    }

    #[test]
    fn namespaces_go_where_they_are_used_and_attributes_are_sorted() {
        // Attributes sort by namespace URI, so xml:lang (http://www.w3.org/...)
        // comes before a:z (urn:a).
        let xml = r#"<r:root xmlns:r="urn:r" xmlns:unused="urn:u" xmlns:b="urn:b" xmlns:a="urn:a" xmlns="urn:d">
<child b:z="1" a:z="2" plain="3" xml:lang="en"><r:again/><r:other xmlns:r="urn:r2"/></child></r:root>"#;
        assert_eq!(
            c14n(xml),
            "<r:root xmlns:r=\"urn:r\">\n<child xmlns=\"urn:d\" xmlns:a=\"urn:a\" xmlns:b=\"urn:b\" plain=\"3\" xml:lang=\"en\" a:z=\"2\" b:z=\"1\"><r:again></r:again><r:other xmlns:r=\"urn:r2\"></r:other></child></r:root>"
        );
    }

    #[test]
    fn an_undeclared_default_is_written_only_when_one_was_rendered_above() {
        let xml = r#"<a xmlns="urn:a"><b xmlns=""><c/></b></a>"#;
        assert_eq!(
            c14n(xml),
            "<a xmlns=\"urn:a\"><b xmlns=\"\"><c></c></b></a>"
        );
        assert_eq!(
            c14n(r#"<p:a xmlns:p="urn:p" xmlns=""><b/></p:a>"#),
            "<p:a xmlns:p=\"urn:p\"><b></b></p:a>"
        );
    }

    #[test]
    fn what_cannot_be_canonicalized_is_refused() {
        for (xml, expected) in [
            (
                "<!DOCTYPE a [<!ENTITY x SYSTEM \"file:///etc/passwd\">]><a>&x;</a>",
                "DOCTYPE",
            ),
            ("<a>&nbsp;</a>", "not declared"),
            ("<p:a/>", "not declared"),
            (
                "<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><a/>",
                "UTF-8",
            ),
            ("<a></b>", "not well-formed"),
            ("<a/><b/>", "more than one root"),
            ("<a>", "ends before"),
        ] {
            let err = canonicalize(xml.as_bytes()).unwrap_err().to_string();
            assert!(err.contains(expected), "{xml}: {err}");
        }
    }
}
