//! XAdES signatures (ETSI EN 319 132-1) at B-B and B-T: enveloped in an XML
//! document, or detached over the files of an ASiC-E container.
//!
//! References and `SignedInfo` are canonicalized with Exclusive C14N 1.0.
//! The digest is SHA-256; the signature RSA PKCS#1 v1.5 or ECDSA P-256, as
//! the key is.

use std::time::SystemTime;

use base64::Engine as _;
use quick_xml::NsReader;
use quick_xml::events::Event;
use quick_xml::name::ResolveResult;
use sha2::Digest as _;

use super::keys::{Signer, cert_der, timestamp};
use crate::error::{Error, Result};
use crate::xmlc14n::canonicalize;

pub const DS: &str = "http://www.w3.org/2000/09/xmldsig#";
pub const XADES: &str = "http://uri.etsi.org/01903/v1.3.2#";
const EXC_C14N: &str = "http://www.w3.org/2001/10/xml-exc-c14n#";
const ENVELOPED: &str = "http://www.w3.org/2000/09/xmldsig#enveloped-signature";
const SHA256: &str = "http://www.w3.org/2001/04/xmlenc#sha256";
const RSA_SHA256: &str = "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256";
const ECDSA_SHA256: &str = "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha256";
const SIGNED_PROPERTIES: &str = "http://uri.etsi.org/01903#SignedProperties";

const UBL_PREFIX: &str = "urn:oasis:names:specification:ubl:schema:xsd:";
const UBL_EXT: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2";
const UBL_SIG: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonSignatureComponents-2";
const UBL_SAC: &str = "urn:oasis:names:specification:ubl:schema:xsd:SignatureAggregateComponents-2";
const CROSS_INDUSTRY: [&str; 2] = [
    "urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100",
    "urn:un:unece:uncefact:data:SCRDMCCBDACIOMessageStructure:100",
];

fn invalid(message: impl Into<String>) -> Error {
    Error::InvalidRequest(message.into())
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    sha2::Sha256::digest(bytes).into()
}

/// Escapes text for an attribute value or element content.
fn esc(s: &str) -> String {
    quick_xml::escape::escape(s).into_owned()
}

/// What one `ds:Reference` points at.
pub(super) struct Reference {
    pub uri: String,
    pub enveloped: bool,
    pub digest: [u8; 32],
    pub mime: String,
}

/// A signature made but not yet placed: its `ds:Signature` element is written
/// once the timestamp, if any, is known.
pub(super) struct Built {
    id: String,
    signed_info: String,
    signature_value: String,
    key_info: String,
    signed_properties: String,
}

impl Built {
    /// The canonical `ds:SignatureValue` element, which a signature timestamp
    /// covers.
    pub fn timestamp_digest(&self) -> Result<[u8; 32]> {
        let element = format!(
            "<ds:SignatureValue xmlns:ds=\"{DS}\" Id=\"{}-value\">{}</ds:SignatureValue>",
            self.id, self.signature_value
        );
        Ok(sha256(&canonicalize(element.as_bytes())?))
    }

    /// The `ds:Signature` element, with a signature timestamp for B-T.
    pub fn element(&self, timestamp_token: Option<&[u8]>) -> String {
        let unsigned = timestamp_token.map(|token| {
            format!(
                "<xades:UnsignedProperties><xades:UnsignedSignatureProperties>\
                 <xades:SignatureTimeStamp Id=\"{id}-ts\">\
                 <ds:CanonicalizationMethod Algorithm=\"{EXC_C14N}\"/>\
                 <xades:EncapsulatedTimeStamp>{token}</xades:EncapsulatedTimeStamp>\
                 </xades:SignatureTimeStamp></xades:UnsignedSignatureProperties></xades:UnsignedProperties>",
                id = self.id,
                token = b64(token),
            )
        });
        format!(
            "<ds:Signature xmlns:ds=\"{DS}\" Id=\"{id}\">{signed_info}\
             <ds:SignatureValue Id=\"{id}-value\">{value}</ds:SignatureValue>{key_info}\
             <ds:Object><xades:QualifyingProperties xmlns:xades=\"{XADES}\" Target=\"#{id}\">\
             {signed_properties}{unsigned}</xades:QualifyingProperties></ds:Object></ds:Signature>",
            id = self.id,
            signed_info = self.signed_info,
            value = self.signature_value,
            key_info = self.key_info,
            signed_properties = self.signed_properties,
            unsigned = unsigned.unwrap_or_default(),
        )
    }
}

/// How the signed properties name the signing certificate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CertRef {
    /// `SigningCertificateV2`, as EN 319 132 has it: the certificate's
    /// digest.
    V2,
    /// `SigningCertificate`, the digest with the issuer and serial number.
    /// UBL 2.1 validates its signature extension against the XAdES 1.3.2
    /// schema it ships, which predates `SigningCertificateV2`, so a UBL
    /// document stays valid only with this one.
    V1,
}

/// Signs `references` with `signer` as of `now`.
pub(super) fn build(
    signer: &Signer,
    references: &[Reference],
    now: SystemTime,
    cert_ref: CertRef,
) -> Result<Built> {
    let chain = signer.chain();
    let leaf = cert_der(&chain[0])?;
    let mut seed = sha2::Sha256::new();
    for r in references {
        seed.update(r.digest);
    }
    seed.update(timestamp(now).as_bytes());
    let id = format!("xades-{}", hex::encode(&seed.finalize()[..8]));

    let formats: String = references
        .iter()
        .enumerate()
        .map(|(n, r)| {
            format!(
                "<xades:DataObjectFormat ObjectReference=\"#{id}-ref-{n}\"><xades:MimeType>{}</xades:MimeType></xades:DataObjectFormat>",
                esc(&r.mime)
            )
        })
        .collect();
    let signed_properties = format!(
        "<xades:SignedProperties xmlns:xades=\"{XADES}\" xmlns:ds=\"{DS}\" Id=\"{id}-signedprops\">\
         <xades:SignedSignatureProperties><xades:SigningTime>{time}</xades:SigningTime>\
         {signing_certificate}</xades:SignedSignatureProperties>\
         <xades:SignedDataObjectProperties>{formats}</xades:SignedDataObjectProperties></xades:SignedProperties>",
        time = timestamp(now),
        signing_certificate = signing_certificate(&chain[0], &leaf, cert_ref),
    );
    let properties_digest = sha256(&canonicalize(signed_properties.as_bytes())?);

    let mut refs = String::new();
    for (n, r) in references.iter().enumerate() {
        let transforms = if r.enveloped {
            format!(
                "<ds:Transforms><ds:Transform Algorithm=\"{ENVELOPED}\"/><ds:Transform Algorithm=\"{EXC_C14N}\"/></ds:Transforms>"
            )
        } else {
            String::new()
        };
        refs.push_str(&format!(
            "<ds:Reference Id=\"{id}-ref-{n}\" URI=\"{uri}\">{transforms}\
             <ds:DigestMethod Algorithm=\"{SHA256}\"/><ds:DigestValue>{digest}</ds:DigestValue></ds:Reference>",
            uri = esc(&r.uri),
            digest = b64(&r.digest),
        ));
    }
    let ecdsa = signer.is_ecdsa();
    let signed_info = format!(
        "<ds:SignedInfo xmlns:ds=\"{DS}\"><ds:CanonicalizationMethod Algorithm=\"{EXC_C14N}\"/>\
         <ds:SignatureMethod Algorithm=\"{method}\"/>{refs}\
         <ds:Reference Type=\"{SIGNED_PROPERTIES}\" URI=\"#{id}-signedprops\">\
         <ds:Transforms><ds:Transform Algorithm=\"{EXC_C14N}\"/></ds:Transforms>\
         <ds:DigestMethod Algorithm=\"{SHA256}\"/><ds:DigestValue>{props}</ds:DigestValue></ds:Reference>\
         </ds:SignedInfo>",
        method = if ecdsa { ECDSA_SHA256 } else { RSA_SHA256 },
        props = b64(&properties_digest),
    );
    let signature = signer.sign(&canonicalize(signed_info.as_bytes())?)?;
    let signature = if ecdsa {
        ecdsa_raw(&signature)?
    } else {
        signature
    };
    let certs: String = chain
        .iter()
        .map(|c| {
            Ok(format!(
                "<ds:X509Certificate>{}</ds:X509Certificate>",
                b64(&cert_der(c)?)
            ))
        })
        .collect::<Result<_>>()?;
    Ok(Built {
        signature_value: b64(&signature),
        key_info: format!("<ds:KeyInfo><ds:X509Data>{certs}</ds:X509Data></ds:KeyInfo>"),
        id,
        signed_info,
        signed_properties,
    })
}

/// The signed property that names the signing certificate.
fn signing_certificate(cert: &x509_cert::Certificate, der: &[u8], cert_ref: CertRef) -> String {
    let digest = format!(
        "<xades:CertDigest><ds:DigestMethod Algorithm=\"{SHA256}\"/>\
         <ds:DigestValue>{}</ds:DigestValue></xades:CertDigest>",
        b64(&sha256(der))
    );
    match cert_ref {
        CertRef::V2 => format!(
            "<xades:SigningCertificateV2><xades:Cert>{digest}</xades:Cert></xades:SigningCertificateV2>"
        ),
        CertRef::V1 => format!(
            "<xades:SigningCertificate><xades:Cert>{digest}<xades:IssuerSerial>\
             <ds:X509IssuerName>{issuer}</ds:X509IssuerName>\
             <ds:X509SerialNumber>{serial}</ds:X509SerialNumber>\
             </xades:IssuerSerial></xades:Cert></xades:SigningCertificate>",
            issuer = esc(&cert.tbs_certificate.issuer.to_string()),
            serial = decimal(cert.tbs_certificate.serial_number.as_bytes()),
        ),
    }
}

/// A big-endian unsigned integer in decimal, as `ds:X509SerialNumber` takes
/// it.
fn decimal(bytes: &[u8]) -> String {
    let mut digits: Vec<u8> = vec![0];
    for byte in bytes {
        let mut carry = u32::from(*byte);
        for d in digits.iter_mut() {
            let v = u32::from(*d) * 256 + carry;
            *d = (v % 10) as u8;
            carry = v / 10;
        }
        while carry > 0 {
            digits.push((carry % 10) as u8);
            carry /= 10;
        }
    }
    while digits.len() > 1 && digits.last() == Some(&0) {
        digits.pop();
    }
    digits.iter().rev().map(|d| char::from(b'0' + d)).collect()
}

/// The `r || s` XML signatures carry, from a DER ECDSA signature.
fn ecdsa_raw(der: &[u8]) -> Result<Vec<u8>> {
    #[derive(der::Sequence)]
    struct EcdsaSignature<'a> {
        r: der::asn1::UintRef<'a>,
        s: der::asn1::UintRef<'a>,
    }
    use der::Decode as _;
    let sig = EcdsaSignature::from_der(der).map_err(|e| Error::Engine {
        engine: "signer",
        message: format!("the ECDSA signature does not parse: {e}"),
    })?;
    let mut out = vec![0u8; 64];
    for (half, value) in [(0, sig.r.as_bytes()), (32, sig.s.as_bytes())] {
        if value.len() > 32 {
            return Err(Error::Engine {
                engine: "signer",
                message: "an ECDSA P-256 value is longer than 32 bytes".into(),
            });
        }
        out[half + 32 - value.len()..half + 32].copy_from_slice(value);
    }
    Ok(out)
}

// ------------------------------------------------------------ enveloped

/// Where an enveloped signature goes in a document.
pub(super) struct Placement {
    /// The document with any wrapper the signature needs, which is what the
    /// enveloped reference digests.
    pub prepared: Vec<u8>,
    /// The offset in `prepared` the `ds:Signature` element goes at.
    pub at: usize,
    /// How the signature names its certificate: UBL takes the form its own
    /// schemas know.
    pub cert_ref: CertRef,
}

/// Where the signature goes: in a UBL document, in the signature extension
/// UBL defines for it; in other XML, as the last child of the root. A Cross
/// Industry invoice or order has no place for one, so it is refused.
pub(super) fn placement(xml: &[u8]) -> Result<Placement> {
    let mut reader = NsReader::from_reader(xml);
    let mut depth = 0usize;
    let mut root_ns: Option<String> = None;
    let mut root_start_end = 0usize;
    let mut first_child: Option<(String, usize)> = None;
    let mut extensions_end: Option<usize> = None;
    let mut in_extensions = false;
    loop {
        let before = reader.buffer_position() as usize;
        let (ns, event) = reader
            .read_resolved_event()
            .map_err(|e| invalid(format!("the XML is not well-formed: {e}")))?;
        let ns = match ns {
            ResolveResult::Bound(n) => Some(n.into_inner().to_string()),
            _ => None,
        };
        match event {
            Event::DocType(_) => {
                return Err(invalid("the XML has a DOCTYPE, which is not accepted here"));
            }
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(event, Event::Empty(_));
                let local = e.local_name().into_inner().to_string();
                if depth == 0 {
                    if empty {
                        return Err(invalid(
                            "the XML's root element is empty, so it has nothing to sign",
                        ));
                    }
                    root_ns = Some(ns.clone().unwrap_or_default());
                    root_start_end = reader.buffer_position() as usize;
                } else if depth == 1 && first_child.is_none() {
                    first_child = Some((local.clone(), before));
                    in_extensions =
                        ns.as_deref() == Some(UBL_EXT) && local == "UBLExtensions" && !empty;
                }
                if !empty {
                    depth += 1;
                }
            }
            Event::End(_) => {
                depth -= 1;
                if depth == 1 && in_extensions && extensions_end.is_none() {
                    extensions_end = Some(before);
                    in_extensions = false;
                }
                if depth == 0 {
                    let root_ns = root_ns.unwrap_or_default();
                    if CROSS_INDUSTRY.contains(&root_ns.as_str()) {
                        return Err(invalid(
                            "a Cross Industry invoice or order has no place for an XML signature; sign it in an ASiC-E container instead",
                        ));
                    }
                    if root_ns.starts_with(UBL_PREFIX) {
                        return Ok(ubl_placement(xml, root_start_end, extensions_end));
                    }
                    return Ok(Placement {
                        prepared: xml.to_vec(),
                        at: before,
                        cert_ref: CertRef::V2,
                    });
                }
            }
            Event::Eof => return Err(invalid("the XML ends before its root element closes")),
            _ => {}
        }
    }
}

/// UBL keeps signatures in `ext:UBLExtensions`, the root's first child: a
/// new `ext:UBLExtension` goes at the end of one already there, or a new
/// `ext:UBLExtensions` right after the root's start tag.
fn ubl_placement(xml: &[u8], root_start_end: usize, extensions_end: Option<usize>) -> Placement {
    let open = format!(
        "<ext:UBLExtension xmlns:ext=\"{UBL_EXT}\"><ext:ExtensionContent>\
         <sig:UBLDocumentSignatures xmlns:sig=\"{UBL_SIG}\" xmlns:sac=\"{UBL_SAC}\">\
         <sac:SignatureInformation>"
    );
    let close = "</sac:SignatureInformation></sig:UBLDocumentSignatures></ext:ExtensionContent></ext:UBLExtension>";
    let (insert_at, open, close) = match extensions_end {
        Some(end) => (end, open, close.to_string()),
        None => (
            root_start_end,
            format!("<ext:UBLExtensions xmlns:ext=\"{UBL_EXT}\">{open}"),
            format!("{close}</ext:UBLExtensions>"),
        ),
    };
    let mut prepared = Vec::with_capacity(xml.len() + open.len() + close.len());
    prepared.extend_from_slice(&xml[..insert_at]);
    prepared.extend_from_slice(open.as_bytes());
    let at = prepared.len();
    prepared.extend_from_slice(close.as_bytes());
    prepared.extend_from_slice(&xml[insert_at..]);
    Placement {
        prepared,
        at,
        cert_ref: CertRef::V1,
    }
}

/// The reference an enveloped signature over the whole document makes.
pub(super) fn enveloped_reference(prepared: &[u8]) -> Result<Reference> {
    Ok(Reference {
        uri: String::new(),
        enveloped: true,
        digest: sha256(&canonicalize(prepared)?),
        mime: "text/xml".into(),
    })
}

/// The document with the signature element at its place.
pub(super) fn place(placement: &Placement, signature: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(placement.prepared.len() + signature.len());
    out.extend_from_slice(&placement.prepared[..placement.at]);
    out.extend_from_slice(signature.as_bytes());
    out.extend_from_slice(&placement.prepared[placement.at..]);
    out
}

// ------------------------------------------------------------- detached

/// A file name as a relative URI reference: everything but RFC 3986's
/// unreserved characters percent-encoded.
pub(super) fn uri_for(name: &str) -> String {
    let mut out = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The reference a detached signature makes to a file of a container.
pub(super) fn detached_reference(name: &str, bytes: &[u8], mime: &str) -> Reference {
    Reference {
        uri: uri_for(name),
        enveloped: false,
        digest: sha256(bytes),
        mime: mime.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::decimal;

    #[test]
    fn serial_numbers_read_in_decimal() {
        assert_eq!(decimal(&[]), "0");
        assert_eq!(decimal(&[0]), "0");
        assert_eq!(decimal(&[0x01, 0x00]), "256");
        assert_eq!(decimal(&[0x00, 0xff, 0xff]), "65535");
        assert_eq!(
            decimal(&[0xff; 16]),
            "340282366920938463463374607431768211455"
        );
    }
}
