mod common;

use std::collections::BTreeMap;

use common::*;
use rusticdoc_template::{compile, validate_with, Format, RenderOptions, Severity};
use serde_json::json;

fn with_partials(partials: &[(&str, &str)]) -> RenderOptions {
    RenderOptions {
        partials: partials
            .iter()
            .map(|(n, t)| (n.to_string(), t.to_string()))
            .collect::<BTreeMap<_, _>>(),
        ..Default::default()
    }
}

const ADDRESS: &str =
    "{% macro block(c) -%}\n{{ c.name }} & partners\n{{ c.city }}\n{%- endmacro %}";

#[test]
fn docx_imports_macros_from_a_text_partial() {
    let doc = docx(
        &(p("{% import \"address.txt\" as address %}")
            + &p("{{ address.block(customer) }}")
            + &p("{% from \"address.txt\" import block %}{{ block(customer) }}")),
    );
    let compiled = compile(Format::Docx, &doc).unwrap();
    let data = json!({"customer": {"name": "Ada <A>", "city": "Nairobi"}});
    let out = compiled
        .render_with(&data, &with_partials(&[("address.txt", ADDRESS)]))
        .unwrap();
    let xml = part(&out, "word/document.xml");
    // The partial's own `&` and the value's `<` are escaped, and its newline
    // is a line break.
    assert!(
        xml.contains(
            "Ada &lt;A&gt; &amp; partners</w:t><w:br/><w:t xml:space=\"preserve\">Nairobi"
        ),
        "{xml}"
    );
    assert!(roxmltree_ok(&xml), "{xml}");
}

fn roxmltree_ok(xml: &str) -> bool {
    // Every `&` starts an entity.
    xml.match_indices('&').all(|(i, _)| {
        ["&amp;", "&lt;", "&gt;", "&quot;", "&apos;"]
            .iter()
            .any(|e| xml[i..].starts_with(e))
    })
}

#[test]
fn a_missing_partial_fails_and_validation_says_so() {
    let doc = docx(&p("{% include \"footer.txt\" %}x"));
    let compiled = compile(Format::Docx, &doc).unwrap();
    let err = compiled
        .render_with(&json!({}), &with_partials(&[("other.txt", "")]))
        .unwrap_err();
    assert!(err.message.contains("footer.txt"), "{err}");
    let found = validate_with(
        Format::Docx,
        &doc,
        &json!({}),
        &with_partials(&[("other.txt", "")]),
    );
    assert!(
        found
            .iter()
            .any(|d| d.severity == Severity::Error && d.message.contains("footer.txt")),
        "{found:?}"
    );
}

#[test]
fn extends_is_refused_in_office_templates() {
    let doc = docx(&p("{% extends \"base.txt\" %}"));
    let err = compile(Format::Docx, &doc).unwrap_err();
    assert!(
        err.message.contains("extends doesn't work in Office"),
        "{err}"
    );
    assert!(err.location.is_some());
}

#[test]
fn break_and_continue_are_refused_in_office_templates() {
    // They would skip the XML that closes the row.
    let doc = docx(&tbl(&[&[
        "{% for i in items %}{% if i.qty == 0 %}{% continue %}{% endif %}{{ i.name }}",
        "{% endfor %}",
    ]]));
    let err = compile(Format::Docx, &doc).unwrap_err();
    assert!(
        err.message.contains("break and continue don't work"),
        "{err}"
    );
    assert!(err.location.is_some());
}
