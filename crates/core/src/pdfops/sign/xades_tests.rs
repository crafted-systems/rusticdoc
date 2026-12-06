//! XAdES and ASiC-E. Set `RUSTICDOC_XADES_DUMP` to a folder to keep what the
//! tests sign, for checking with xmlsec1 or another validator.

use std::sync::Arc;
use std::time::Duration;

use aws_lc_rs::signature::{
    ECDSA_P256_SHA256_FIXED, RSA_PKCS1_2048_8192_SHA256, UnparsedPublicKey,
};
use base64::Engine as _;
use der::{Decode, Encode};
use sha2::{Digest, Sha256};
use x509_cert::Certificate;

use super::tests::{TestKey, self_signed, signer};
use super::{Level, SignOptions, Signing};
use crate::error::Error;
use crate::job::Document;
use crate::xmlc14n::canonicalize;

const T: Duration = Duration::from_secs(30);

const UBL: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
  xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
  xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <cbc:CustomizationID>urn:cen.eu:en16931:2017</cbc:CustomizationID>
  <cbc:ID>INV-1 &amp; co</cbc:ID>
  <cac:AccountingSupplierParty><cac:Party><cbc:EndpointID schemeID="0106">1</cbc:EndpointID></cac:Party></cac:AccountingSupplierParty>
</Invoice>
"#;

fn dump(name: &str, bytes: &[u8]) {
    if let Ok(dir) = std::env::var("RUSTICDOC_XADES_DUMP") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(std::path::Path::new(&dir).join(name), bytes).unwrap();
    }
}

fn between<'a>(text: &'a str, open: &str, close: &str) -> &'a str {
    let from = text.find(open).unwrap_or_else(|| panic!("no {open}"));
    let to = from + text[from..].find(close).unwrap() + close.len();
    &text[from..to]
}

fn inner<'a>(text: &'a str, open: &str, close: &str) -> &'a str {
    let from = text.find(open).unwrap() + open.len();
    let to = from + text[from..].find(close).unwrap();
    &text[from..to]
}

fn unb64(s: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD.decode(s).unwrap()
}

/// Checks the signature value over `SignedInfo` and the `SignedProperties`
/// digest, as a validator would, from the certificate in `KeyInfo`.
fn check_signature(signed: &str, ecdsa: bool) {
    let signed_info = between(signed, "<ds:SignedInfo", "</ds:SignedInfo>");
    let value = unb64(inner(signed, "-value\">", "</ds:SignatureValue>"));
    let cert = unb64(inner(
        signed,
        "<ds:X509Certificate>",
        "</ds:X509Certificate>",
    ));
    let cert = Certificate::from_der(&cert).unwrap();
    let spki = cert
        .tbs_certificate
        .subject_public_key_info
        .subject_public_key
        .raw_bytes();
    let message = canonicalize(signed_info.as_bytes()).unwrap();
    if ecdsa {
        assert_eq!(value.len(), 64);
        UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, spki)
            .verify(&message, &value)
            .unwrap();
    } else {
        UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, spki)
            .verify(&message, &value)
            .unwrap();
    }
    let props = between(
        signed,
        "<xades:SignedProperties",
        "</xades:SignedProperties>",
    );
    let digest = Sha256::digest(canonicalize(props.as_bytes()).unwrap());
    let props_ref = between(
        signed_info,
        "Type=\"http://uri.etsi.org/01903#SignedProperties\"",
        "</ds:Reference>",
    );
    assert_eq!(
        unb64(inner(props_ref, "<ds:DigestValue>", "</ds:DigestValue>")),
        digest.as_slice()
    );
    // The signing certificate is the one in KeyInfo.
    let cert_digest = Sha256::digest(cert.to_der().unwrap());
    assert_eq!(
        unb64(inner(props, "<ds:DigestValue>", "</ds:DigestValue>")),
        cert_digest.as_slice()
    );
}

fn signing(key: &TestKey) -> Signing {
    Signing::with_default(signer(key))
}

#[tokio::test]
async fn a_ubl_invoice_is_signed_inside_its_signature_extension() {
    for (alg, ecdsa, name) in [
        (&rcgen::PKCS_RSA_SHA256, false, "ubl-rsa.xml"),
        (&rcgen::PKCS_ECDSA_P256_SHA256, true, "ubl-ecdsa.xml"),
    ] {
        let key = self_signed(alg);
        let signing = signing(&key);
        let out = signing
            .sign(
                &Document::new("invoice.xml", UBL.as_bytes().to_vec()),
                &SignOptions::default(),
                T,
            )
            .await
            .unwrap();
        dump(name, &out.bytes);
        if name == "ubl-rsa.xml" {
            dump("cert.pem", key.cert_pem.as_bytes());
        }
        let signed = String::from_utf8(out.bytes.to_vec()).unwrap();
        // The extension is the root's first child, and the invoice is otherwise as it was.
        let root_end =
            signed.find("CommonBasicComponents-2\">").unwrap() + "CommonBasicComponents-2\">".len();
        assert!(signed[root_end..].starts_with("<ext:UBLExtensions"));
        let signature = between(&signed, "<ds:Signature ", "</ds:Signature>");
        let without = signed.replacen(signature, "", 1);
        let wrapper = between(&without, "<ext:UBLExtensions", "</ext:UBLExtensions>");
        assert_eq!(without.replacen(wrapper, "", 1), UBL);
        // The enveloped reference digests the document without the signature.
        let digest = Sha256::digest(canonicalize(without.as_bytes()).unwrap());
        let doc_ref = between(&signed, "URI=\"\"", "</ds:Reference>");
        assert!(doc_ref.contains("enveloped-signature"));
        assert_eq!(
            unb64(inner(doc_ref, "<ds:DigestValue>", "</ds:DigestValue>")),
            digest.as_slice()
        );
        check_signature(&signed, ecdsa);
        assert!(
            !signed.contains("UnsignedProperties"),
            "B-B has no timestamp"
        );
        // UBL's schemas know only the first form of the certificate
        // reference: digest, issuer and serial number.
        assert!(!signed.contains("SigningCertificateV2"));
        let cert = between(
            &signed,
            "<xades:SigningCertificate>",
            "</xades:SigningCertificate>",
        );
        assert!(cert.contains("<ds:X509IssuerName>"), "{cert}");
        let serial = inner(cert, "<ds:X509SerialNumber>", "</ds:X509SerialNumber>");
        assert!(serial.bytes().all(|b| b.is_ascii_digit()), "{serial}");
    }
}

#[tokio::test]
async fn other_xml_takes_the_signature_last_and_cross_industry_xml_is_refused() {
    let key = self_signed(&rcgen::PKCS_ECDSA_P256_SHA256);
    let signing = signing(&key);
    let doc = "<order xmlns=\"urn:example\"><line>1</line></order>";
    let out = signing
        .sign_xml(
            &Document::new("order.xml", doc.as_bytes().to_vec()),
            &SignOptions::default(),
            T,
        )
        .await
        .unwrap();
    dump("plain.xml", &out.bytes);
    let signed = String::from_utf8(out.bytes.to_vec()).unwrap();
    assert!(signed.starts_with("<order xmlns=\"urn:example\"><line>1</line><ds:Signature "));
    assert!(signed.ends_with("</ds:Signature></order>"));
    assert!(signed.contains("<xades:SigningCertificateV2>"));
    check_signature(&signed, true);

    let cii = "<rsm:CrossIndustryInvoice xmlns:rsm=\"urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100\"><x/></rsm:CrossIndustryInvoice>";
    let err = signing
        .sign_xml(
            &Document::new("cii.xml", cii.as_bytes().to_vec()),
            &SignOptions::default(),
            T,
        )
        .await
        .unwrap_err();
    assert!(err.to_string().contains("ASiC-E"), "{err}");
}

#[tokio::test]
async fn xml_signatures_refuse_what_only_pdfs_have_and_levels_past_b_t() {
    let key = self_signed(&rcgen::PKCS_ECDSA_P256_SHA256);
    let signing = signing(&key);
    let doc = Document::new("a.xml", b"<a><b/></a>".to_vec());
    for (options, expected) in [
        (
            SignOptions {
                level: Some(Level::BLt),
                ..Default::default()
            },
            "up to b-t",
        ),
        (
            SignOptions {
                level: Some(Level::BT),
                ..Default::default()
            },
            "timestamp authority",
        ),
        (
            SignOptions {
                certify: Some(super::DocMdp::NoChanges),
                ..Default::default()
            },
            "PDF signatures only",
        ),
    ] {
        let err = signing.sign_xml(&doc, &options, T).await.unwrap_err();
        assert!(err.to_string().contains(expected), "{err}");
    }
    // A service default past B-T gives an XML signature B-T, which needs the authority.
    let lt = Signing::with_default(signer(&key)).with_level(Level::BLt);
    let err = lt
        .sign_xml(&doc, &SignOptions::default(), T)
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Status(503, _)), "{err}");
}

#[tokio::test]
async fn an_asic_e_container_signs_each_file_detached() {
    let key = self_signed(&rcgen::PKCS_RSA_SHA256);
    let signing = Arc::new(signing(&key));
    let files = vec![
        Document::new("invoice.xml", UBL.as_bytes().to_vec()),
        Document::new("Invoice INV-1.pdf", b"%PDF-1.7 not really".to_vec()),
    ];
    let out = signing
        .asic(files.clone(), &SignOptions::default(), "invoice.asice", T)
        .await
        .unwrap();
    dump("invoice.asice", &out.bytes);
    // `mimetype` first, stored, with no extra field: readers find it at 38.
    assert_eq!(&out.bytes[30..38], b"mimetype");
    assert_eq!(
        &out.bytes[38..38 + super::asic::MIMETYPE.len()],
        super::asic::MIMETYPE.as_bytes()
    );

    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(out.bytes.to_vec())).unwrap();
    let names: Vec<String> = zip.file_names().map(|n| n.unwrap().into_owned()).collect();
    for name in [
        "mimetype",
        "invoice.xml",
        "Invoice INV-1.pdf",
        "META-INF/manifest.xml",
        "META-INF/signatures001.xml",
    ] {
        assert!(names.iter().any(|n| n == name), "{name} in {names:?}");
    }
    let mut signatures = String::new();
    std::io::Read::read_to_string(
        &mut zip.by_name("META-INF/signatures001.xml").unwrap(),
        &mut signatures,
    )
    .unwrap();
    assert!(signatures.contains("<asic:XAdESSignatures"));
    for file in &files {
        let uri = super::xades::uri_for(&file.name);
        let reference = between(&signatures, &format!("URI=\"{uri}\""), "</ds:Reference>");
        assert!(!reference.contains("Transform"));
        assert_eq!(
            unb64(inner(reference, "<ds:DigestValue>", "</ds:DigestValue>")),
            Sha256::digest(&file.bytes).as_slice()
        );
    }
    assert!(signatures.contains("URI=\"Invoice%20INV-1.pdf\""));
    assert!(signatures.contains("<xades:MimeType>application/pdf</xades:MimeType>"));
    check_signature(&signatures, false);

    for (files, expected) in [
        (vec![], "at least one file"),
        (vec![Document::new("a/b.xml", vec![1])], "plain file names"),
        (vec![Document::new("mimetype", vec![1])], "plain file names"),
        (
            vec![
                Document::new("a.xml", vec![1]),
                Document::new("a.xml", vec![2]),
            ],
            "two files are named",
        ),
    ] {
        let err = signing
            .asic(files, &SignOptions::default(), "x.asice", T)
            .await
            .unwrap_err();
        assert!(err.to_string().contains(expected), "{err}");
    }
}
