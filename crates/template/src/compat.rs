//! Jinja features beyond minijinja's built-ins, for every template kind:
//! Office, text and PDF form tags.
//!
//! - Python-style methods on text, lists and objects: `name.upper()`,
//!   `notes.split(",")`, `prices.items()`, `data.get("vat", 0)`;
//! - the `joiner()` and `cycler()` functions;
//! - text filters: `wordwrap`, `wordcount`, `center`, `striptags`;
//! - `filesizeformat`, for a number of bytes;
//! - `xmlattr`, for attributes in an HTML or XML template.
//!
//! `urlencode` comes with minijinja itself.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use minijinja::value::{from_args, Kwargs, Object, ObjectRepr, Rest, Value, ValueKind};
use minijinja::{Environment, Error, ErrorKind, State};

use crate::compute::MAX_WIDTH;

/// Adds the methods, functions and filters to an environment.
pub fn add(env: &mut Environment<'_>) {
    env.set_unknown_method_callback(minijinja_contrib::pycompat::unknown_method_callback);
    env.add_function("joiner", minijinja_contrib::globals::joiner);
    env.add_function("cycler", cycler);
    env.add_filter("wordwrap", wordwrap);
    env.add_filter("wordcount", |v: &Value| -> Result<Value, Error> {
        minijinja_contrib::filters::wordcount(&Value::from(text("wordcount", v)?))
    });
    env.add_filter("center", center);
    env.add_filter("striptags", |v: &Value| -> Result<Value, Error> {
        Ok(Value::from(minijinja_contrib::filters::striptags(text(
            "striptags",
            v,
        )?)))
    });
    env.add_filter("filesizeformat", filesizeformat);
    env.add_filter("xmlattr", xmlattr);
}

fn invalid(msg: impl Into<String>) -> Error {
    Error::new(ErrorKind::InvalidOperation, msg.into())
}

/// A value as text: strings as they are, numbers and booleans written out,
/// `null` as nothing. Lists and objects are refused.
fn text(name: &str, value: &Value) -> Result<String, Error> {
    match value.kind() {
        ValueKind::None | ValueKind::Undefined => Ok(String::new()),
        ValueKind::String | ValueKind::Number | ValueKind::Bool => Ok(match value.as_str() {
            Some(s) => s.to_string(),
            None => value.to_string(),
        }),
        kind => Err(invalid(format!(
            "{name}: expected text or a number, got {kind}"
        ))),
    }
}

/// `cycler("odd", "even")`: `next()` gives each value in turn, starting
/// again after the last; `current` is the value `next()` gives next, and
/// `reset()` goes back to the first.
fn cycler(items: Rest<Value>) -> Result<Value, Error> {
    #[derive(Debug)]
    struct Cycler {
        items: Vec<Value>,
        pos: AtomicUsize,
    }

    impl Object for Cycler {
        fn repr(self: &Arc<Self>) -> ObjectRepr {
            ObjectRepr::Plain
        }

        fn get_value(self: &Arc<Self>, key: &Value) -> Option<Value> {
            (key.as_str() == Some("current"))
                .then(|| self.items[self.pos.load(Ordering::Relaxed)].clone())
        }

        fn call_method(
            self: &Arc<Self>,
            _state: &mut State<'_, '_>,
            method: &str,
            args: &[Value],
        ) -> Result<Value, Error> {
            let () = from_args(args)?;
            match method {
                "next" => {
                    let at = self.pos.load(Ordering::Relaxed);
                    self.pos
                        .store((at + 1) % self.items.len(), Ordering::Relaxed);
                    Ok(self.items[at].clone())
                }
                "reset" => {
                    self.pos.store(0, Ordering::Relaxed);
                    // So `{{ c.reset() }}` prints nothing.
                    Ok(Value::from(""))
                }
                _ => Err(Error::from(ErrorKind::UnknownMethod)),
            }
        }
    }

    if items.is_empty() {
        return Err(invalid("cycler: give it at least one value"));
    }
    Ok(Value::from_object(Cycler {
        items: items.0,
        pos: AtomicUsize::new(0),
    }))
}

/// A width argument: at least 1 and at most [`MAX_WIDTH`].
fn width(name: &str, width: i64) -> Result<usize, Error> {
    if width < 1 || width as u64 > MAX_WIDTH as u64 {
        return Err(invalid(format!(
            "{name}: the width is {width}; use 1 to {MAX_WIDTH}"
        )));
    }
    Ok(width as usize)
}

/// `wordwrap(width=79, break_long_words=true, break_on_hyphens=true,
/// wrapstring="\n")`: lines of at most `width` characters, broken between
/// words. Jinja's positional form, `wordwrap(40)`, works too.
fn wordwrap(value: &Value, columns: Option<i64>, kwargs: Kwargs) -> Result<Value, Error> {
    let text = text("wordwrap", value)?;
    let columns = match (columns, kwargs.get::<Option<i64>>("width")?) {
        (Some(_), Some(_)) => {
            return Err(invalid(
                "wordwrap: give the width once, as wordwrap(40) or width=40",
            ));
        }
        (Some(w), None) | (None, Some(w)) => w,
        (None, None) => 79,
    };
    let columns = width("wordwrap", columns)?;
    let mut rest = vec![("width".to_string(), Value::from(columns))];
    for key in ["break_long_words", "break_on_hyphens", "wrapstring"] {
        if let Some(v) = kwargs.get::<Option<Value>>(key)? {
            rest.push((key.to_string(), v));
        }
    }
    kwargs.assert_all_used()?;
    minijinja_contrib::filters::wordwrap(&Value::from(text), Kwargs::from_iter(rest))
}

/// `center(width=80, fill=" ")`: the text in the middle of `width`
/// characters. Text already that wide or wider is left as it is.
fn center(value: &Value, columns: Option<i64>, kwargs: Kwargs) -> Result<Value, Error> {
    let text = text("center", value)?;
    let columns = width("center", columns.unwrap_or(80))?;
    let fill: Option<String> = kwargs.get("fill")?;
    kwargs.assert_all_used()?;
    let fill = match fill.as_deref() {
        None => ' ',
        Some(f) => {
            let mut chars = f.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => c,
                _ => return Err(invalid("center: fill is one character")),
            }
        }
    };
    let len = text.chars().count();
    if len >= columns {
        return Ok(Value::from(text));
    }
    // Python puts the odd space on the right.
    let left = (columns - len) / 2;
    let right = columns - len - left;
    let mut out = String::with_capacity(columns);
    out.extend(std::iter::repeat_n(fill, left));
    out.push_str(&text);
    out.extend(std::iter::repeat_n(fill, right));
    Ok(Value::from(out))
}

/// `filesizeformat(binary=false)`: `13.4 kB` for 13400, or `13.1 KiB` with
/// `binary=true`.
fn filesizeformat(value: &Value, binary: Option<bool>) -> Result<Value, Error> {
    let bytes = match value.kind() {
        ValueKind::Number => f64::try_from(value.clone())?,
        ValueKind::String => value
            .as_str()
            .unwrap_or_default()
            .trim()
            .parse::<f64>()
            .map_err(|_| invalid(format!("filesizeformat: {value:?} is not a number")))?,
        kind => {
            return Err(invalid(format!(
                "filesizeformat: expected a number of bytes, got {kind}"
            )));
        }
    };
    if !bytes.is_finite() {
        return Err(invalid("filesizeformat: the size is not a finite number"));
    }
    Ok(Value::from(minijinja_contrib::filters::filesizeformat(
        bytes, binary,
    )))
}

/// `xmlattr(autospace=true)`: an object's entries as ` key="value"`
/// attributes, values escaped, entries that are `null` or undefined left out.
/// A key that could end the attribute list, with a space, `/`, `>`, `=` or a
/// quote in it, is an error.
fn xmlattr(state: &State, value: &Value, autospace: Option<bool>) -> Result<Value, Error> {
    if value.kind() != ValueKind::Map {
        return Err(invalid(format!(
            "xmlattr: expected an object of attributes, got {}",
            value.kind()
        )));
    }
    let mut out = String::new();
    for key in value.try_iter()? {
        let item = value.get_item(&key)?;
        if item.is_none() || item.is_undefined() {
            continue;
        }
        let key = key.as_str().map_or_else(|| key.to_string(), str::to_string);
        if key.is_empty()
            || key
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || "/>=\"'<&".contains(c))
        {
            return Err(invalid(format!(
                "xmlattr: {key:?} is not an attribute name"
            )));
        }
        let text = item
            .as_str()
            .map_or_else(|| item.to_string(), str::to_string);
        if !out.is_empty() || autospace.unwrap_or(true) {
            out.push(' ');
        }
        out.push_str(&key);
        out.push_str("=\"");
        for c in text.chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&#x27;"),
                c if c.is_control() && !matches!(c, '\t' | '\n' | '\r') => {}
                c => out.push(c),
            }
        }
        out.push('"');
    }
    // Already escaped, so an HTML template must not escape it again.
    let _ = state;
    Ok(Value::from_safe_string(out))
}

#[cfg(test)]
mod tests {
    use minijinja::{context, Environment, UndefinedBehavior};

    fn env() -> Environment<'static> {
        let mut env = Environment::new();
        env.set_undefined_behavior(UndefinedBehavior::Strict);
        super::add(&mut env);
        env
    }

    fn render(source: &str, ctx: minijinja::Value) -> String {
        env().render_str(source, ctx).unwrap()
    }

    fn fails(source: &str) -> String {
        env()
            .render_str(source, context! {})
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn python_methods() {
        let ctx = context! { s => "Hello World", d => context! { a => 1, b => 2 } };
        assert_eq!(render("{{ s.upper() }}", ctx.clone()), "HELLO WORLD");
        assert_eq!(render("{{ s.startswith('He') }}", ctx.clone()), "True");
        assert_eq!(
            render("{{ s.split() | join('|') }}", ctx.clone()),
            "Hello|World"
        );
        assert_eq!(
            render(
                "{% for k, v in d.items() %}{{ k }}{{ v }}{% endfor %}",
                ctx.clone()
            ),
            "a1b2"
        );
        assert_eq!(render("{{ d.get('c', 9) }} {{ d.get('a') }}", ctx), "9 1");
    }

    #[test]
    fn joiner_and_cycler() {
        assert_eq!(
            render(
                "{% set j = joiner(', ') %}{% for x in [1, 2, 3] %}{{ j() }}{{ x }}{% endfor %}",
                context! {}
            ),
            "1, 2, 3"
        );
        assert_eq!(
            render(
                "{% set c = cycler('odd', 'even') %}{{ c.next() }} {{ c.next() }} {{ c.current }} {{ c.next() }}{{ c.reset() }} {{ c.next() }}",
                context! {}
            ),
            "odd even odd odd odd"
        );
        assert!(fails("{{ cycler() }}").contains("at least one value"));
    }

    #[test]
    fn wordwrap_both_ways() {
        let ctx = context! { s => "one two three four" };
        assert_eq!(
            render("{{ s | wordwrap(9) }}", ctx.clone()),
            "one two\nthree\nfour"
        );
        assert_eq!(
            render("{{ s | wordwrap(width=9, wrapstring='|') }}", ctx),
            "one two|three|four"
        );
        assert!(fails("{{ 'a' | wordwrap(0) }}").contains("use 1 to"));
        assert!(fails("{{ 'a' | wordwrap(3, width=4) }}").contains("once"));
    }

    #[test]
    fn center_wordcount_striptags() {
        assert_eq!(render("[{{ 'ab' | center(7) }}]", context! {}), "[  ab   ]");
        assert_eq!(
            render("[{{ 'ab' | center(6, fill='-') }}]", context! {}),
            "[--ab--]"
        );
        assert_eq!(render("[{{ 'abc' | center(2) }}]", context! {}), "[abc]");
        assert_eq!(
            render("{{ 'one, two three' | wordcount }}", context! {}),
            "3"
        );
        assert_eq!(
            render(
                "{{ '<p>A &amp; <b>B</b>&nbsp;C</p>' | striptags }}",
                context! {}
            ),
            "A & B C"
        );
        assert!(fails("{{ [1] | center(4) }}").contains("expected text"));
    }

    #[test]
    fn filesizes() {
        assert_eq!(
            render("{{ 13400 | filesizeformat }}", context! {}),
            "13.4 kB"
        );
        assert_eq!(
            render("{{ 1024 | filesizeformat(true) }}", context! {}),
            "1.0 KiB"
        );
        assert_eq!(
            render("{{ '300' | filesizeformat }}", context! {}),
            "300 Bytes"
        );
    }

    #[test]
    fn xml_attributes() {
        let ctx = context! { a => context! { class => "x\"y", id => (), title => "<a & b>" } };
        assert_eq!(
            render("<p{{ a | xmlattr }}>", ctx.clone()),
            "<p class=\"x&quot;y\" title=\"&lt;a &amp; b&gt;\">"
        );
        let mut env = env();
        env.set_auto_escape_callback(|_| minijinja::AutoEscape::Html);
        assert_eq!(
            env.render_str("<p{{ a | xmlattr }}>", ctx).unwrap(),
            "<p class=\"x&quot;y\" title=\"&lt;a &amp; b&gt;\">",
            "not escaped twice"
        );
        assert!(fails("{{ {'on click': 1} | xmlattr }}").contains("not an attribute name"));
        assert!(fails("{{ 'x' | xmlattr }}").contains("expected an object"));
    }

    #[test]
    fn urlencode_is_there() {
        assert_eq!(
            render("{{ 'a b&c' | urlencode }}", context! {}),
            "a%20b%26c"
        );
    }
}
