//! Templates other templates use: `{% include "footer.txt" %}`,
//! `{% import "money.txt" as money %}`, `{% from "address.txt" import block %}`
//! and, in text templates, `{% extends "letter.html" %}`.
//!
//! A partial is a text template. The engine does not fetch partials: the
//! caller finds the names a template uses with [`referenced`], looks each one
//! up (a stored template, a file next to the template, a part sent with the
//! request) and passes their text in [`crate::RenderOptions::partials`].
//! A name that is not there fails the render with `template not found`,
//! unless the tag says `ignore missing`.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use minijinja::Environment;
use regex::Regex;

use crate::filters::xml_illegal;

/// Most partials one render may use.
pub const MAX_PARTIALS: usize = 64;

/// Most bytes the partials of one render may hold together.
pub const MAX_PARTIAL_BYTES: usize = 4 * 1024 * 1024;

/// Deepest a chain of partials may go: a partial that uses a partial that
/// uses a partial, and so on.
pub const MAX_DEPTH: usize = 8;

/// A statement tag that names other templates.
static USES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)^\{%[-+]?\s*(include|import|from|extends)\b(.*?)[-+]?%\}$").unwrap()
});

/// `{% raw %}` and `{% endraw %}`, with any whitespace control.
static RAW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\{%[-+]?\s*raw\s*[-+]?%\}$").unwrap());
static ENDRAW: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{%[-+]?\s*endraw\s*[-+]?%\}").unwrap());

/// `ignore missing` at the end of an `include`.
static IGNORE_MISSING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bignore\s+missing\s*$").unwrap());

/// `with context` or `without context` at the end of an `include`.
static CONTEXT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(with|without)\s+context\s*$").unwrap());

/// A string, or a list of strings: a template's name written as text.
static LITERAL: LazyLock<Regex> = LazyLock::new(|| {
    let q = r#"(?:"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#;
    Regex::new(&format!(
        r"^(?:{q}|\[\s*(?:{q}\s*(?:,\s*{q}\s*)*,?\s*)?\])$"
    ))
    .unwrap()
});

/// A quoted string.
static QUOTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""((?:[^"\\]|\\.)*)"|'((?:[^'\\]|\\.)*)'"#).unwrap());

/// A name a template's tags give to another template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Use {
    pub name: String,
    /// The tag says `ignore missing`: a name found nowhere renders as nothing.
    pub optional: bool,
}

/// The names a template's tags give to `include`, `import`, `from` and
/// `extends`, in order and once each. Only names written as text are found:
/// `{% include "footer.txt" %}`, and each of `{% include ["a.txt", "b.txt"] %}`.
/// A name held in a variable is only known once the data arrives, so the
/// caller cannot fetch it beforehand. Tags inside comments and `{% raw %}`
/// blocks are text, not uses. A name only ever used under `ignore missing` is
/// optional.
pub fn referenced(source: &str) -> Vec<Use> {
    let mut uses: Vec<Use> = Vec::new();
    for tag in statements(source) {
        let Some((names, optional)) = literal_names(tag) else {
            continue;
        };
        for name in names {
            match uses.iter_mut().find(|u| u.name == name) {
                Some(seen) => seen.optional &= optional,
                None => uses.push(Use { name, optional }),
            }
        }
    }
    uses
}

/// True when a tag picks the template it uses from a variable, as in
/// `{% include name %}` or `{% import page ~ ".txt" as p %}`, so which
/// partial it needs is only known at render.
pub fn picks_by_variable(source: &str) -> bool {
    statements(source).any(|tag| USES.is_match(tag) && literal_names(tag).is_none())
}

/// For an `include`, `import`, `from` or `extends` tag whose template is
/// written as text (a string, or a list of strings), those names and whether
/// the tag says `ignore missing`.
fn literal_names(tag: &str) -> Option<(Vec<String>, bool)> {
    let found = USES.captures(tag)?;
    let keyword = &found[1];
    let mut args = found[2].trim();
    let mut optional = false;
    match keyword {
        "include" => {
            // `ignore missing`, `with context` and `without context` may
            // follow the name, in that order.
            if let Some(m) = CONTEXT.find(args) {
                args = args[..m.start()].trim_end();
            }
            if let Some(m) = IGNORE_MISSING.find(args) {
                optional = true;
                args = args[..m.start()].trim_end();
            }
        }
        "import" => args = args.rsplit_once(" as ").map_or(args, |(a, _)| a).trim(),
        "from" => args = args.rsplit_once(" import ").map_or(args, |(a, _)| a).trim(),
        _ => {}
    }
    if !LITERAL.is_match(args) {
        return None;
    }
    let names = QUOTED
        .captures_iter(args)
        .map(|q| unescape(q.get(1).or_else(|| q.get(2)).unwrap().as_str()))
        .filter(|name| !name.is_empty())
        .collect();
    Some((names, optional))
}

/// The statement tags of a template that run: not those inside a comment or
/// a `{% raw %}` block, which are printed or dropped as text.
fn statements(source: &str) -> impl Iterator<Item = &str> {
    let mut rest = source;
    std::iter::from_fn(move || {
        while let Some(at) = rest.find('{') {
            let close = match rest.as_bytes().get(at + 1) {
                Some(b'#') => "#}",
                Some(b'%') => "%}",
                Some(b'{') => "}}",
                _ => {
                    rest = &rest[at + 1..];
                    continue;
                }
            };
            let Some(len) = rest[at + 2..].find(close) else {
                rest = "";
                return None;
            };
            let tag = &rest[at..at + 2 + len + 2];
            rest = &rest[at + tag.len()..];
            if close != "%}" {
                continue;
            }
            if RAW.is_match(tag) {
                // Everything up to `{% endraw %}` is printed as written.
                match ENDRAW.find(rest) {
                    Some(end) => rest = &rest[end.end()..],
                    None => rest = "",
                }
                continue;
            }
            return Some(tag);
        }
        rest = "";
        None
    })
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            }
            c => out.push(c),
        }
    }
    out
}

/// True when a template's tags name another template.
pub fn uses_partials(source: &str) -> bool {
    !referenced(source).is_empty()
}

/// Lets an environment load `partials` by name.
///
/// In an Office template a partial's own text lands inside the document's
/// XML, so `breaks` is set: the text between its tags is escaped as a value
/// would be, with each newline becoming the format's line break (`breaks`
/// may be empty). Text templates leave it as written.
pub fn install(
    env: &mut Environment<'_>,
    partials: &BTreeMap<String, String>,
    breaks: Option<&str>,
) {
    if partials.is_empty() {
        return;
    }
    let sources: Arc<BTreeMap<String, String>> = Arc::new(
        partials
            .iter()
            .map(|(name, text)| {
                let text = match breaks {
                    Some(breaks) => escape_text(text, breaks),
                    None => text.clone(),
                };
                (name.clone(), text)
            })
            .collect(),
    );
    env.set_loader(move |name| Ok(sources.get(name).cloned()));
}

/// `source` with the text outside its tags escaped for XML, newlines as
/// `breaks`. Tags, comments and `{% raw %}` blocks are left as they are.
fn escape_text(source: &str, breaks: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    let mut raw = false;
    loop {
        let next = rest.find('{').map(|at| {
            let close = match rest.as_bytes().get(at + 1) {
                Some(b'{') => Some("}}"),
                Some(b'%') => Some("%}"),
                Some(b'#') => Some("#}"),
                _ => None,
            };
            (at, close)
        });
        let Some((at, close)) = next else {
            literal(&mut out, rest, breaks, raw);
            break;
        };
        let Some(close) = close else {
            literal(&mut out, &rest[..=at], breaks, raw);
            rest = &rest[at + 1..];
            continue;
        };
        let Some(end) = rest[at + 2..].find(close) else {
            literal(&mut out, rest, breaks, raw);
            break;
        };
        let end = at + 2 + end + 2;
        literal(&mut out, &rest[..at], breaks, raw);
        let tag = &rest[at..end];
        let inner = tag[2..tag.len() - 2].trim().trim_matches(['-', '+']).trim();
        if close == "%}" && inner == "raw" {
            raw = true;
        } else if close == "%}" && inner == "endraw" {
            raw = false;
        }
        out.push_str(tag);
        rest = &rest[end..];
    }
    out
}

fn literal(out: &mut String, text: &str, breaks: &str, raw: bool) {
    for c in text.chars() {
        match c {
            c if xml_illegal(c) => {}
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\n' if !raw && !breaks.is_empty() => out.push_str(breaks),
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_names_a_template_uses() {
        let source = r#"
            {% import "money.txt" as money %}
            {%- from 'address.txt' import block, line as l -%}
            {% include "footer.txt" ignore missing %}
            {% include ["a.txt", "b.txt"] %}
            {% include name %}
            {% extends "base.html" %}
            {% include "footer.txt" %}
            {{ "not.txt" }} {% set x = "nor.txt" %}
        "#;
        let names: Vec<_> = referenced(source).into_iter().map(|u| u.name).collect();
        assert_eq!(
            names,
            [
                "money.txt",
                "address.txt",
                "footer.txt",
                "a.txt",
                "b.txt",
                "base.html"
            ]
        );
        // Used once with `ignore missing` and once without: needed.
        assert!(referenced(source).iter().all(|u| !u.optional));
        assert!(uses_partials(source));
        assert!(!uses_partials("{{ x }} {% if a %}{% endif %}"));
    }

    #[test]
    fn comments_raw_blocks_and_ignore_missing() {
        let source = r#"{# {% include "commented.txt" %} #}
            {% raw %}{% include "shown.txt" %}{% endraw %}
            {%- raw -%}{% import "also.txt" as a %}{%- endraw -%}
            {% include ["maybe.txt", "or.txt"] ignore missing %}
            {{ "{% include 'printed.txt' %}" }}
            {% include "needed.txt" %}"#;
        assert_eq!(
            referenced(source),
            [
                Use {
                    name: "maybe.txt".into(),
                    optional: true
                },
                Use {
                    name: "or.txt".into(),
                    optional: true
                },
                Use {
                    name: "needed.txt".into(),
                    optional: false
                },
            ]
        );
        assert!(!uses_partials("{# {% include 'x' %} #}"));
        assert!(picks_by_variable("{% include name ignore missing %}"));
        assert!(picks_by_variable("{%- import page ~ '.txt' as p %}"));
        assert!(referenced("{% import page ~ '.txt' as p %}{% include x or 'y' %}").is_empty());
        assert_eq!(
            referenced(
                "{% include 'a' ignore missing with context %}{% from \"b\" import c as d %}"
            ),
            [
                Use {
                    name: "a".into(),
                    optional: true
                },
                Use {
                    name: "b".into(),
                    optional: false
                },
            ]
        );
        assert!(!picks_by_variable(
            "{% include 'a.txt' %}{# {% include x %} #}"
        ));
    }

    #[test]
    fn office_partials_escape_their_own_text() {
        let source =
            "a & b <c>\n{{ x }}{% if y %}\n{% endif %}{# <no> #}{% raw %}r & \n{% endraw %}";
        assert_eq!(
            escape_text(source, "<br/>"),
            "a &amp; b &lt;c&gt;<br/>{{ x }}{% if y %}<br/>{% endif %}{# <no> #}{% raw %}r &amp; \n{% endraw %}"
        );
        assert_eq!(escape_text("{ x } {", ""), "{ x } {");
    }

    #[test]
    fn loads_by_name_and_names_what_is_missing() {
        let mut env = Environment::new();
        let partials = BTreeMap::from([(
            "money.txt".to_string(),
            "{% macro amount(x) %}EUR {{ x }}{% endmacro %}".to_string(),
        )]);
        install(&mut env, &partials, None);
        let out = env
            .render_str(
                "{% import 'money.txt' as m %}{{ m.amount(3) }}{% include 'nope.txt' ignore missing %}",
                minijinja::context! {},
            )
            .unwrap();
        assert_eq!(out, "EUR 3");
        let err = env
            .render_str("{% include 'nope.txt' %}", minijinja::context! {})
            .unwrap_err();
        assert!(
            err.to_string().contains("non-existing template 'nope.txt'"),
            "{err}"
        );
    }
}
