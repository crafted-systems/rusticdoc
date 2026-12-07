//! UBL 2.1 invoices and credit notes that carry their PDF, as Peppol BIS
//! Billing 3.0 lets them: an `AdditionalDocumentReference` whose attachment
//! is the PDF in base64. The XML is only read to find where that element
//! goes; nothing in it is resolved, and a document with a DOCTYPE is refused.

use base64::Engine as _;
use quick_xml::NsReader;
use quick_xml::escape::{escape, unescape};
use quick_xml::events::Event;
use quick_xml::name::ResolveResult;

use crate::error::{Error, Result};

const CAC: &[u8] = b"urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2";
const CBC: &[u8] = b"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";
const INVOICE: &[u8] = b"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2";
const CREDIT_NOTE: &[u8] = b"urn:oasis:names:specification:ubl:schema:xsd:CreditNote-2";

/// The children of an Invoice that come after `AdditionalDocumentReference`,
/// in schema order.
const AFTER_IN_INVOICE: &[&str] = &[
    "ProjectReference",
    "Signature",
    "AccountingSupplierParty",
    "AccountingCustomerParty",
    "PayeeParty",
    "BuyerCustomerParty",
    "SellerSupplierParty",
    "TaxRepresentativeParty",
    "Delivery",
    "DeliveryTerms",
    "PaymentMeans",
    "PaymentTerms",
    "PrepaidPayment",
    "AllowanceCharge",
    "TaxExchangeRate",
    "PricingExchangeRate",
    "PaymentExchangeRate",
    "PaymentAlternativeExchangeRate",
    "TaxTotal",
    "WithholdingTaxTotal",
    "LegalMonetaryTotal",
    "InvoiceLine",
];

/// The same for a CreditNote, whose order differs.
const AFTER_IN_CREDIT_NOTE: &[&str] = &[
    "StatementDocumentReference",
    "OriginatorDocumentReference",
    "Signature",
    "AccountingSupplierParty",
    "AccountingCustomerParty",
    "PayeeParty",
    "BuyerCustomerParty",
    "SellerSupplierParty",
    "TaxRepresentativeParty",
    "Delivery",
    "DeliveryTerms",
    "PaymentMeans",
    "PaymentTerms",
    "TaxExchangeRate",
    "PricingExchangeRate",
    "PaymentExchangeRate",
    "PaymentAlternativeExchangeRate",
    "AllowanceCharge",
    "TaxTotal",
    "LegalMonetaryTotal",
    "CreditNoteLine",
];

fn invalid(message: impl Into<String>) -> Error {
    Error::InvalidRequest(message.into())
}

/// Where the attachment goes in a UBL document, and the document's own ID.
struct Place {
    at: usize,
    id: String,
}

fn find_place(xml: &[u8]) -> Result<Place> {
    let mut reader = NsReader::from_reader(xml);
    let mut depth = 0usize;
    let mut after: Option<&[&str]> = None;
    let mut id: Option<String> = None;
    let mut id_from: Option<usize> = None;
    loop {
        let before = reader.buffer_position() as usize;
        let (ns, event) = reader
            .read_resolved_event()
            .map_err(|e| invalid(format!("the UBL is not well-formed XML: {e}")))?;
        let ns: Option<Vec<u8>> = match ns {
            ResolveResult::Bound(n) => Some(n.into_inner().as_bytes().to_vec()),
            _ => None,
        };
        match event {
            Event::DocType(_) => {
                return Err(invalid(
                    "the UBL has a DOCTYPE, which an invoice never needs",
                ));
            }
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(event, Event::Empty(_));
                let local = e.local_name();
                let local = local.into_inner();
                if depth == 0 {
                    after = match (ns.as_deref(), local) {
                        (Some(INVOICE), "Invoice") => Some(AFTER_IN_INVOICE),
                        (Some(CREDIT_NOTE), "CreditNote") => Some(AFTER_IN_CREDIT_NOTE),
                        _ => {
                            return Err(invalid("the XML is not a UBL 2.1 Invoice or CreditNote"));
                        }
                    };
                } else if depth == 1 {
                    let order = after.unwrap_or_default();
                    let is_cac = ns.as_deref() == Some(CAC);
                    if is_cac && order.contains(&local) {
                        let id = id.ok_or_else(|| invalid("the UBL has no cbc:ID"))?;
                        return Ok(Place { at: before, id });
                    }
                    if ns.as_deref() == Some(CBC) && local == "ID" && !empty {
                        id_from = Some(reader.buffer_position() as usize);
                    }
                }
                if !empty {
                    depth += 1;
                }
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                if depth == 1
                    && let Some(from) = id_from.take()
                {
                    let raw = std::str::from_utf8(&xml[from..before])
                        .map_err(|_| invalid("the UBL's cbc:ID is not UTF-8"))?;
                    let text =
                        unescape(raw).map_err(|e| invalid(format!("the UBL's cbc:ID: {e}")))?;
                    id = Some(text.trim().to_string());
                }
                if depth == 0 {
                    return Err(invalid(
                        "the UBL has no AccountingSupplierParty, which every invoice has",
                    ));
                }
            }
            Event::Eof => return Err(invalid("the UBL ends before its root element closes")),
            _ => {}
        }
    }
}

/// The UBL document with the PDF attached after any references it has,
/// under the document's own ID. The element declares its namespaces, so it
/// reads the same whatever prefixes the document uses.
pub fn attach_pdf(ubl: &[u8], pdf: &[u8], file_name: &str) -> Result<Vec<u8>> {
    let place = find_place(ubl)?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(pdf);
    let element = format!(
        "<cac:AdditionalDocumentReference xmlns:cac=\"{cac}\" xmlns:cbc=\"{cbc}\">\
         <cbc:ID>{id}</cbc:ID>\
         <cac:Attachment><cbc:EmbeddedDocumentBinaryObject mimeCode=\"application/pdf\" filename=\"{name}\">{encoded}</cbc:EmbeddedDocumentBinaryObject></cac:Attachment>\
         </cac:AdditionalDocumentReference>",
        cac = std::str::from_utf8(CAC).unwrap_or_default(),
        cbc = std::str::from_utf8(CBC).unwrap_or_default(),
        id = escape(place.id.as_str()),
        name = escape(file_name),
    );
    let mut out = Vec::with_capacity(ubl.len() + element.len() + 2);
    out.extend_from_slice(&ubl[..place.at]);
    out.extend_from_slice(element.as_bytes());
    out.extend_from_slice(b"\n  ");
    out.extend_from_slice(&ubl[place.at..]);
    Ok(out)
}

/// The most PDFs a UBL document may carry for [`page_count`] to count them.
const MAX_COUNTED_ATTACHMENTS: usize = 100;

/// How many pages the PDFs a UBL invoice or credit note carries have, all of
/// them together: every `cbc:EmbeddedDocumentBinaryObject` whose `mimeCode`
/// is `application/pdf`, which includes the one `ubl` attaches. For a caller
/// that meters by length, as a PDF's count is.
///
/// `None` when the XML is not a UBL Invoice or CreditNote, which has no
/// pages. Once the root says it is one, anything that would leave a PDF out
/// of the count is an error, never a lower number: no PDF, more than
/// [`MAX_COUNTED_ATTACHMENTS`], one that is not plain base64 or can't be read
/// (an encrypted one among them), XML that breaks off, or the time running
/// out. Each PDF is counted and let go as soon as its element closes.
pub fn page_count(xml: &[u8], deadline: &crate::pdfops::Deadline) -> Result<Option<u32>> {
    let mut reader = NsReader::from_reader(xml);
    let mut depth = 0usize;
    // The base64 of the PDF being read, without its whitespace, while inside one.
    let mut text: Option<Vec<u8>> = None;
    let mut counted = 0usize;
    let mut total: u32 = 0;
    loop {
        let (ns, event) = match reader.read_resolved_event() {
            Ok(read) => read,
            // Before the root, it is not a UBL document; after, a broken one.
            Err(_) if depth == 0 => return Ok(None),
            Err(e) => return Err(invalid(format!("the UBL is not well-formed XML: {e}"))),
        };
        let ns: Option<Vec<u8>> = match ns {
            ResolveResult::Bound(n) => Some(n.into_inner().as_bytes().to_vec()),
            _ => None,
        };
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(event, Event::Empty(_));
                let local = e.local_name();
                let local = local.into_inner();
                if depth == 0 {
                    match (ns.as_deref(), local) {
                        (Some(INVOICE), "Invoice") | (Some(CREDIT_NOTE), "CreditNote") => {}
                        _ => return Ok(None),
                    }
                    if empty {
                        return Err(invalid("the UBL carries no PDF"));
                    }
                }
                if text.is_some() {
                    return Err(invalid(
                        "an embedded document in the UBL has elements inside it",
                    ));
                }
                if ns.as_deref() == Some(CBC) && local == "EmbeddedDocumentBinaryObject" {
                    let mut pdf = false;
                    for attribute in e.attributes() {
                        let attribute = attribute
                            .map_err(|e| invalid(format!("the UBL is not well-formed XML: {e}")))?;
                        if attribute.key.local_name().into_inner() == "mimeCode" {
                            // The media type, without any parameters. One
                            // written with entities is not read as a PDF,
                            // and `ubl` never writes one so.
                            let value = attribute.value.as_ref();
                            let media = value.split(';').next().unwrap_or_default();
                            pdf = media.trim().eq_ignore_ascii_case("application/pdf");
                        }
                    }
                    if pdf {
                        if counted == MAX_COUNTED_ATTACHMENTS {
                            return Err(invalid(format!(
                                "the UBL carries more than {MAX_COUNTED_ATTACHMENTS} PDFs"
                            )));
                        }
                        if empty {
                            return Err(invalid("a PDF in the UBL is empty"));
                        }
                        text = Some(Vec::new());
                    }
                }
                if !empty {
                    depth += 1;
                }
            }
            Event::Text(ref t) => {
                if let Some(text) = text.as_mut() {
                    let raw: &[u8] = AsRef::<[u8]>::as_ref(&**t);
                    text.extend(raw.iter().filter(|b| !b.is_ascii_whitespace()));
                }
            }
            Event::CData(ref t) => {
                if let Some(text) = text.as_mut() {
                    let raw: &[u8] = AsRef::<[u8]>::as_ref(&**t);
                    text.extend(raw.iter().filter(|b| !b.is_ascii_whitespace()));
                }
            }
            // A reader of the XML would put the character in; skipping it
            // could change the PDF, so a PDF written with one is not counted.
            Event::GeneralRef(_) if text.is_some() => {
                return Err(invalid("a PDF in the UBL is written with an entity"));
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                if let Some(encoded) = text.take() {
                    deadline.check()?;
                    let pdf = base64::engine::general_purpose::STANDARD
                        .decode(&encoded)
                        .map_err(|e| invalid(format!("a PDF in the UBL is not base64: {e}")))?;
                    drop(encoded);
                    let pages =
                        crate::pdfops::page_count(&crate::job::Document::new("attached.pdf", pdf))?;
                    total = total.saturating_add(pages);
                    counted += 1;
                }
                if depth == 0 {
                    if counted == 0 {
                        return Err(invalid("the UBL carries no PDF"));
                    }
                    return Ok(Some(total));
                }
            }
            Event::DocType(_) if depth == 0 => return Ok(None),
            Event::Eof if depth == 0 => return Ok(None),
            Event::Eof => return Err(invalid("the UBL ends before its root element closes")),
            _ => {}
        }
    }
}

/// As [`page_count`], off the async threads and behind the blocking permits.
pub async fn page_count_off_thread(
    xml: bytes::Bytes,
    timeout: std::time::Duration,
) -> Result<Option<u32>> {
    crate::pdfops::blocking(timeout, move |deadline| page_count(&xml, &deadline)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    const INVOICE_DOC: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
  xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
  xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <cbc:ID>INV-1 &amp; 2</cbc:ID>
  <cac:AdditionalDocumentReference><cbc:ID>timesheet</cbc:ID></cac:AdditionalDocumentReference>
  <cac:AccountingSupplierParty/>
  <cac:InvoiceLine><cbc:ID>1</cbc:ID></cac:InvoiceLine>
</Invoice>"#;

    #[test]
    fn the_pdf_goes_after_the_other_references_under_the_invoice_id() {
        let out = attach_pdf(INVOICE_DOC.as_bytes(), b"%PDF-1.7", "INV \"1\".pdf").unwrap();
        let out = String::from_utf8(out).unwrap();
        let attached = out
            .find("<cbc:ID>INV-1 &amp; 2</cbc:ID><cac:Attachment>")
            .unwrap();
        assert!(out.find("timesheet").unwrap() < attached);
        assert!(attached < out.find("<cac:AccountingSupplierParty/>").unwrap());
        assert!(out.contains(
            r#"filename="INV &quot;1&quot;.pdf">JVBERi0xLjc=</cbc:EmbeddedDocumentBinaryObject>"#
        ));
        // Still one well-formed document.
        roxmltree_free_check(&out);
    }

    /// Every element closes: the result parses to the end.
    fn roxmltree_free_check(xml: &str) {
        let mut reader = NsReader::from_reader(xml.as_bytes());
        loop {
            match reader.read_resolved_event() {
                Ok((_, Event::Eof)) => break,
                Ok(_) => {}
                Err(e) => panic!("{e}"),
            }
        }
    }

    #[test]
    fn a_credit_note_takes_it_before_its_statement_reference() {
        let doc = r#"<cn:CreditNote xmlns:cn="urn:oasis:names:specification:ubl:schema:xsd:CreditNote-2"
  xmlns:a="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
  xmlns:b="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <b:ID>CN-9</b:ID><a:StatementDocumentReference/><a:AccountingSupplierParty/></cn:CreditNote>"#;
        let out = String::from_utf8(attach_pdf(doc.as_bytes(), b"x", "cn.pdf").unwrap()).unwrap();
        assert!(
            out.find("AdditionalDocumentReference").unwrap()
                < out.find("a:StatementDocumentReference").unwrap()
        );
        assert!(out.contains("<cbc:ID>CN-9</cbc:ID>"));
    }

    #[test]
    fn the_count_is_the_pages_of_every_pdf_the_ubl_carries() {
        use crate::pdfops::fixtures;
        let count = |xml: &[u8]| page_count(xml, &fixtures::far());
        let once = attach_pdf(INVOICE_DOC.as_bytes(), &fixtures::pages(3), "a.pdf").unwrap();
        assert_eq!(count(&once).unwrap(), Some(3));
        // A PDF the invoice already carried counts too, so a count is never
        // lower than what the document holds.
        let twice = attach_pdf(&once, &fixtures::pages(2), "b.pdf").unwrap();
        assert_eq!(count(&twice).unwrap(), Some(5));

        // Wrapped base64, other prefixes, a credit note, and a picture that
        // is not counted.
        let b64 = base64::engine::general_purpose::STANDARD.encode(fixtures::pages(4));
        let wrapped: Vec<String> = b64
            .as_bytes()
            .chunks(76)
            .map(|c| String::from_utf8(c.to_vec()).unwrap())
            .collect();
        let doc = format!(
            r#"<cn:CreditNote xmlns:cn="urn:oasis:names:specification:ubl:schema:xsd:CreditNote-2"
  xmlns:a="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
  xmlns:b="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <b:ID>CN-9</b:ID>
  <a:AdditionalDocumentReference><b:ID>logo</b:ID><a:Attachment><b:EmbeddedDocumentBinaryObject mimeCode="image/png">iVBORw0KGgo=</b:EmbeddedDocumentBinaryObject></a:Attachment></a:AdditionalDocumentReference>
  <a:AdditionalDocumentReference><b:ID>CN-9</b:ID><a:Attachment><b:EmbeddedDocumentBinaryObject mimeCode=" Application/PDF; name=cn.pdf">
{}
</b:EmbeddedDocumentBinaryObject></a:Attachment></a:AdditionalDocumentReference>
  <a:AccountingSupplierParty/></cn:CreditNote>"#,
            wrapped.join("\n")
        );
        assert_eq!(count(doc.as_bytes()).unwrap(), Some(4));

        // XML that is not a UBL document has no pages, and is no error.
        for other in [
            "<note>x</note>",
            "<!DOCTYPE note><note/>",
            "not xml at all",
            "",
            "<rsm:CrossIndustryInvoice xmlns:rsm=\"urn:x\"/>",
        ] {
            assert_eq!(count(other.as_bytes()).unwrap(), None, "{other}");
        }
    }

    #[test]
    fn a_count_that_would_leave_a_pdf_out_is_an_error() {
        use crate::pdfops::fixtures;
        let pdf = base64::engine::general_purpose::STANDARD.encode(fixtures::pages(1));
        let carrying = |body: &str| {
            INVOICE_DOC.replace(
                "<cac:AccountingSupplierParty/>",
                &format!("<cac:AdditionalDocumentReference><cbc:ID>x</cbc:ID><cac:Attachment>{body}</cac:Attachment></cac:AdditionalDocumentReference><cac:AccountingSupplierParty/>"),
            )
        };
        for (doc, expected) in [
            (INVOICE_DOC.to_string(), "carries no PDF"),
            (
                carrying(
                    r#"<cbc:EmbeddedDocumentBinaryObject mimeCode="application/pdf">not base64!</cbc:EmbeddedDocumentBinaryObject>"#,
                ),
                "not base64",
            ),
            (
                carrying(r#"<cbc:EmbeddedDocumentBinaryObject mimeCode="application/pdf"/>"#),
                "empty",
            ),
            (
                carrying(
                    r#"<cbc:EmbeddedDocumentBinaryObject mimeCode="application/pdf">aGVsbG8=</cbc:EmbeddedDocumentBinaryObject>"#,
                ),
                "",
            ),
            (
                carrying(&format!(
                    r#"<cbc:EmbeddedDocumentBinaryObject mimeCode="application/pdf">{}&#x3D;</cbc:EmbeddedDocumentBinaryObject>"#,
                    pdf.trim_end_matches('=')
                )),
                "entity",
            ),
            (
                carrying(&format!(
                    r#"<cbc:EmbeddedDocumentBinaryObject mimeCode="application/pdf">{pdf}<x/></cbc:EmbeddedDocumentBinaryObject>"#
                )),
                "elements inside",
            ),
            (
                carrying(&format!(
                    r#"<cbc:EmbeddedDocumentBinaryObject mimeCode="application/pdf">{pdf}</cbc:EmbeddedDocumentBinaryObject>"#
                ))
                .replace("</Invoice>", ""),
                "ends before",
            ),
            (
                carrying(
                    &format!(r#"<cbc:EmbeddedDocumentBinaryObject mimeCode="application/pdf">{pdf}</cbc:EmbeddedDocumentBinaryObject>"#)
                        .repeat(MAX_COUNTED_ATTACHMENTS + 1),
                ),
                "more than 100",
            ),
        ] {
            let err = page_count(doc.as_bytes(), &fixtures::far())
                .unwrap_err()
                .to_string();
            assert!(err.contains(expected), "{expected}: {err}");
        }

        // Out of time is an error too, never a partial count.
        let late = crate::pdfops::Deadline::new(std::time::Duration::ZERO);
        let once = attach_pdf(INVOICE_DOC.as_bytes(), &fixtures::pages(1), "a.pdf").unwrap();
        assert!(page_count(&once, &late).is_err());
    }

    #[test]
    fn other_xml_and_doctypes_are_refused() {
        for (doc, expected) in [
            (
                "<rsm:CrossIndustryInvoice xmlns:rsm=\"urn:x\"/>",
                "not a UBL 2.1",
            ),
            (
                "<!DOCTYPE Invoice [<!ENTITY x SYSTEM \"file:///etc/passwd\">]><Invoice/>",
                "DOCTYPE",
            ),
            (
                "<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\"></Invoice>",
                "AccountingSupplierParty",
            ),
            (
                "<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\"><cbc:ID xmlns:cbc=\"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2\">1</cbc:ID>",
                "ends before",
            ),
            (
                "<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\"",
                "not well-formed",
            ),
        ] {
            let err = attach_pdf(doc.as_bytes(), b"x", "a.pdf")
                .unwrap_err()
                .to_string();
            assert!(err.contains(expected), "{doc}: {err}");
        }
    }
}
