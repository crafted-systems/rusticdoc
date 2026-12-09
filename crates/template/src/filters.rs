//! The document filters: `currency`, `number`, `date` and `t`, and the
//! minijinja environment that carries them. The rich filters live in
//! `crate::rich`.

use std::borrow::Cow;
use std::fmt::Write as _;
use std::sync::Arc;

use chrono::format::{Fixed, Item, Numeric, StrftimeItems};
use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Utc};
use minijinja::value::{Kwargs, Value, ValueKind};
use minijinja::{AutoEscape, Environment, Error, ErrorKind, UndefinedBehavior};

use crate::locale::{self, DateNames, Decimals, LocaleData, Zone};
use crate::rich::{self, Mode};
use crate::translate::Translator;
use crate::{RenderOptions, Settings};

/// `{{ 1234.5 | currency("EUR") }}` gives `EUR 1,234.50`. Without a code the
/// template's `{% settings currency=... %}` applies.
pub fn currency(value: f64, code: Option<String>) -> String {
    let negative = value < 0.0;
    let cents = (value.abs() * 100.0).round() as u64;
    let whole = cents / 100;
    let frac = cents % 100;
    let digits = whole.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let sign = if negative { "-" } else { "" };
    match code {
        Some(code) if !code.is_empty() => format!("{sign}{code} {grouped}.{frac:02}"),
        _ => format!("{sign}{grouped}.{frac:02}"),
    }
}

/// `{{ d | date("%d/%m/%Y") }}` formats an ISO 8601 string or unix seconds.
/// Values with a zone, and unix times, are shown in `timezone` (an offset
/// such as `+02:00`, or an IANA zone such as `Europe/Paris`; UTC otherwise).
/// The default format is `%Y-%m-%d`. Names are English.
pub fn date(value: &Value, format: Option<&str>, timezone: Option<&str>) -> Result<String, Error> {
    date_in(value, format, timezone, None)
}

/// [`date`] with month and day names from `names`, when given.
pub(crate) fn date_in(
    value: &Value,
    format: Option<&str>,
    timezone: Option<&str>,
    names: Option<&DateNames>,
) -> Result<String, Error> {
    let fmt = format.unwrap_or("%Y-%m-%d");
    let naive = parse_when(value, timezone, "date")?;
    let invalid = || {
        Error::new(
            ErrorKind::InvalidOperation,
            format!("date: invalid format {fmt:?}"),
        )
    };
    let mut out = String::new();
    match names {
        None => write!(out, "{}", naive.format(fmt)).map_err(|_| invalid())?,
        Some(names) => {
            let items = localized_items(fmt, names, &naive).ok_or_else(invalid)?;
            write!(out, "{}", naive.format_with_items(items.iter())).map_err(|_| invalid())?
        }
    }
    Ok(out)
}

/// The local date and time `value` names: an ISO 8601 string or unix seconds.
/// Values with a zone, and unix times, are read in `timezone`. `filter` names
/// the calling filter in errors.
fn parse_when(value: &Value, timezone: Option<&str>, filter: &str) -> Result<NaiveDateTime, Error> {
    let zone = Zone::parse(timezone.unwrap_or("UTC"))
        .map_err(|e| Error::new(ErrorKind::InvalidOperation, e))?;
    if let Some(s) = value.as_str() {
        let s = s.trim();
        if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
            Ok(zone.local(&dt))
        } else if let Ok(dt) = DateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S%z") {
            Ok(zone.local(&dt))
        } else if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f") {
            Ok(dt)
        } else if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S%.f") {
            Ok(dt)
        } else if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M") {
            Ok(dt)
        } else if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
            Ok(d.and_hms_opt(0, 0, 0).unwrap_or_default())
        } else {
            Err(Error::new(
                ErrorKind::InvalidOperation,
                format!("{filter}: cannot parse {s:?}; use ISO 8601 or unix seconds"),
            ))
        }
    } else if let Some(n) = value.as_i64() {
        unix(n as f64, &zone, filter)
    } else if let Ok(n) = f64::try_from(value.clone()) {
        unix(n, &zone, filter)
    } else {
        Err(Error::new(
            ErrorKind::InvalidOperation,
            format!(
                "{filter}: expected a string or a number, got {}",
                value.kind()
            ),
        ))
    }
}

/// First spreadsheet date number this filter writes: 1 March 1900.
const FIRST_SERIAL: i64 = 61;

/// `{{ d | excel_date }}` gives the number a spreadsheet stores for a date:
/// the days since 30 December 1899, with the time of day as a fraction. Alone
/// in a cell it fills a number cell, and the cell's own date format shows it
/// as a date. Values are read as [`date`] reads them. Dates before 1 March
/// 1900 are refused: Excel counts a 29 February 1900 that never happened, so
/// the numbers before it differ between applications.
pub fn excel_date(value: &Value, timezone: Option<&str>) -> Result<Value, Error> {
    use chrono::Timelike;
    let when = parse_when(value, timezone, "excel_date")?;
    let epoch = NaiveDate::from_ymd_opt(1899, 12, 30).unwrap_or_default();
    let days = (when.date() - epoch).num_days();
    if days < FIRST_SERIAL {
        return Err(Error::new(
            ErrorKind::InvalidOperation,
            format!(
                "excel_date: {} is before 1 March 1900, the first date a spreadsheet numbers reliably",
                when.date()
            ),
        ));
    }
    let secs = f64::from(when.num_seconds_from_midnight()) + f64::from(when.nanosecond()) / 1e9;
    if secs == 0.0 {
        Ok(Value::from(days))
    } else {
        Ok(Value::from(days as f64 + secs / 86_400.0))
    }
}

/// The format's items with month, weekday and AM/PM names in the language.
/// A month name reads as it does in a date ("5 января") when the format has
/// a day of the month, and as it does alone ("январь") otherwise.
fn localized_items<'a>(
    fmt: &'a str,
    names: &DateNames,
    when: &NaiveDateTime,
) -> Option<Vec<Item<'a>>> {
    use chrono::{Datelike, Timelike};
    let items: Vec<Item<'a>> = StrftimeItems::new(fmt).collect();
    if items.iter().any(|i| matches!(i, Item::Error)) {
        return None;
    }
    let in_date = items
        .iter()
        .any(|i| matches!(i, Item::Numeric(Numeric::Day, _)));
    let month = when.month0() as usize;
    let weekday = when.weekday().num_days_from_monday() as usize;
    let (wide, short) = if in_date { (0, 1) } else { (2, 3) };
    let am_pm = names.am_pm[usize::from(when.hour() >= 12)];
    Some(
        items
            .into_iter()
            .map(|item| {
                let text = match &item {
                    Item::Fixed(Fixed::LongMonthName) => names.months[wide][month].to_string(),
                    Item::Fixed(Fixed::ShortMonthName) => names.months[short][month].to_string(),
                    Item::Fixed(Fixed::LongWeekdayName) => names.weekdays[0][weekday].to_string(),
                    Item::Fixed(Fixed::ShortWeekdayName) => names.weekdays[1][weekday].to_string(),
                    Item::Fixed(Fixed::UpperAmPm) => am_pm.to_string(),
                    Item::Fixed(Fixed::LowerAmPm) => am_pm.to_lowercase(),
                    _ => return item,
                };
                Item::OwnedLiteral(text.into())
            })
            .collect(),
    )
}

fn unix(secs: f64, zone: &Zone, filter: &str) -> Result<NaiveDateTime, Error> {
    let whole = secs.floor();
    let nanos = ((secs - whole) * 1e9) as u32;
    Utc.timestamp_opt(whole as i64, nanos)
        .single()
        .map(|dt| zone.local(&dt))
        .ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidOperation,
                format!("{filter}: time out of range"),
            )
        })
}

/// Most decimals `number` writes.
const MAX_DECIMALS: i64 = 20;

/// `{{ 1234.5 | number }}` gives `1,234.5`, and `number(2)` gives
/// `1,234.50`: up to three decimals, or exactly as many as asked, with the
/// language's separators when it has formatting data.
pub(crate) fn number(
    value: f64,
    decimals: Option<i64>,
    locale: Option<&LocaleData>,
) -> Result<String, Error> {
    let decimals = match decimals {
        None => Decimals::Upto3,
        Some(n) if (0..=MAX_DECIMALS).contains(&n) => Decimals::Exactly(n as usize),
        Some(n) => {
            return Err(Error::new(
                ErrorKind::InvalidOperation,
                format!("number: decimals must be from 0 to {MAX_DECIMALS}, not {n}"),
            ))
        }
    };
    let data = locale.map_or(&locale::PLAIN, |l| &l.number);
    Ok(locale::format_number(data, value, decimals))
}

/// Characters XML 1.0 forbids; they are dropped from every value, which also
/// keeps the part separator (NUL) out of rendered text.
pub fn xml_illegal(c: char) -> bool {
    matches!(c, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}')
}

fn write_xml_escaped(
    out: &mut minijinja::Output,
    s: &str,
    breaks: &str,
    escape: bool,
) -> std::fmt::Result {
    for c in s.chars() {
        match c {
            c if xml_illegal(c) => {}
            '&' if escape => out.write_str("&amp;")?,
            '<' if escape => out.write_str("&lt;")?,
            '>' if escape => out.write_str("&gt;")?,
            '\n' if escape && !breaks.is_empty() => out.write_str(breaks)?,
            c => out.write_char(c)?,
        }
    }
    Ok(())
}

/// The expression environment for a template with these settings. Output is
/// XML-escaped; `breaks` is the markup a newline in a value becomes. The rich
/// filters are present but refuse to run: there is no package to put their
/// content in.
pub fn environment_for(settings: &Settings, breaks: &'static str) -> Environment<'static> {
    office_environment(settings, breaks, Mode::Text)
}

/// [`environment_for`] with the rich filters in the given mode.
pub(crate) fn office_environment(
    settings: &Settings,
    breaks: &'static str,
    mode: Mode,
) -> Environment<'static> {
    let mut env = Environment::new();
    env.set_undefined_behavior(UndefinedBehavior::Strict);
    env.set_fuel(Some(5_000_000));
    env.set_auto_escape_callback(|_| AutoEscape::Custom(Cow::Borrowed("xml")));
    env.set_formatter(move |out, state, value| {
        if let Some(token) = value.downcast_object_ref::<rich::Token>() {
            return rich::write_token(out, token, mode);
        }
        if value
            .downcast_object_ref::<crate::assets::Asset>()
            .is_some()
        {
            return Err(crate::assets::printed());
        }
        if !matches!(state.auto_escape(), AutoEscape::Custom(c) if c == "xml") {
            // Turning escaping off must not let a value forge a marker.
            return minijinja::escape_formatter(out, state, &rich::scrubbed(value));
        }
        if value.is_undefined() || value.is_none() {
            return Ok(());
        }
        write_xml_escaped(out, &value.to_string(), breaks, !value.is_safe()).map_err(Error::from)
    });
    add_document_filters(
        &mut env,
        Arc::new(Context::new(settings, &RenderOptions::default())),
        false,
    );
    // What makes a typed sheet cell empty. A render that prints undefined
    // values as empty widens it to undefined values; see
    // [`undefined_as_empty`].
    env.add_test("__blank", |v: Value| v.is_none());
    rich::add_filters(&mut env, mode);
    crate::compute::add_filters(&mut env, settings.lang.as_deref());
    env
}

/// Everything the document filters read for one render: the template's
/// settings with the request's on top.
#[derive(Debug, Clone, Default)]
pub(crate) struct Context {
    timezone: Option<String>,
    currency: Option<String>,
    /// Formatting data, when the language has some.
    locale: Option<&'static LocaleData>,
    translator: Translator,
}

impl Context {
    pub(crate) fn new(settings: &Settings, options: &RenderOptions) -> Self {
        let translator = Translator::new(settings, options);
        Self {
            timezone: options
                .timezone
                .clone()
                .or_else(|| settings.timezone.clone()),
            currency: options
                .currency
                .clone()
                .or_else(|| settings.currency.clone()),
            locale: translator.lang().and_then(locale::find),
            translator,
        }
    }

    fn currency(&self, value: f64, code: Option<String>) -> String {
        let code = code.or_else(|| self.currency.clone());
        match self.locale {
            // No language keeps the output `currency` has always had.
            None => currency(value, code),
            Some(l) => locale::format_currency(&l.number, value, code.as_deref().unwrap_or("")),
        }
    }

    fn date(&self, value: &Value, format: Option<&str>) -> Result<String, Error> {
        date_in(
            value,
            format,
            self.timezone.as_deref(),
            self.locale.map(|l| l.dates),
        )
    }

    fn excel_date(&self, value: &Value) -> Result<Value, Error> {
        excel_date(value, self.timezone.as_deref())
    }

    /// `t`, `t(count=n)` and `t(name=…)`. With `count`, the text is the
    /// plural form `key.one`, `key.few` and so on that `n` takes in the
    /// render's language, else `key.other`, else `key`. Each argument then
    /// fills its `{name}` in the text, in one pass, so a value is never read
    /// for placeholders itself: `count` as `number` writes it, anything else
    /// as it prints, numbers without grouping (a year stays `2026`). `{{` and
    /// `}}` write a brace.
    fn translate(&self, key: &str, kwargs: &Kwargs, lenient: bool) -> Result<String, Error> {
        let names: Vec<String> = kwargs.args().map(str::to_string).collect();
        if names.is_empty() {
            return Ok(self.translator.translate(key));
        }
        let mut values = std::collections::BTreeMap::new();
        for name in &names {
            values.insert(name.as_str(), kwargs.get::<Value>(name)?);
        }
        let text = match values.get("count") {
            None => self.translator.translate(key),
            Some(n) => {
                let written = match n.kind() {
                    ValueKind::Number => n.to_string(),
                    ValueKind::String if crate::plural::is_number(n.as_str().unwrap_or("")) => {
                        n.as_str().unwrap_or_default().trim().to_string()
                    }
                    ValueKind::Undefined | ValueKind::None if lenient => String::new(),
                    kind => {
                        return Err(Error::new(
                            ErrorKind::InvalidOperation,
                            format!("t: count is a number, got {kind} {n}"),
                        ));
                    }
                };
                let category = crate::plural::category(self.translator.lang(), &written);
                self.translator.translate_plural(key, category)
            }
        };
        let mut out = String::with_capacity(text.len());
        let mut rest = text.as_str();
        while let Some(at) = rest.find(['{', '}']) {
            out.push_str(&rest[..at]);
            let tail = &rest[at..];
            if tail.starts_with("{{") || tail.starts_with("}}") {
                out.push_str(&tail[..1]);
                rest = &tail[2..];
                continue;
            }
            let filled = tail.strip_prefix('{').and_then(|inner| {
                let end = inner.find('}')?;
                let value = values.get(&inner[..end])?;
                Some((value, &inner[..end], end + 2))
            });
            match filled {
                Some((value, name, len)) => {
                    out.push_str(&self.placeholder(name, value)?);
                    rest = &tail[len..];
                }
                None => {
                    out.push_str(&tail[..1]);
                    rest = &tail[1..];
                }
            }
        }
        out.push_str(rest);
        Ok(out)
    }

    /// How `t` writes the value of `{name}`.
    fn placeholder(&self, name: &str, value: &Value) -> Result<String, Error> {
        Ok(match value.kind() {
            ValueKind::Number if name == "count" => {
                number(f64::try_from(value.clone())?, None, self.locale)?
            }
            ValueKind::Undefined | ValueKind::None => String::new(),
            _ => value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_string),
        })
    }
}

/// Adds `currency`, `number`, `date`, `excel_date` and `t` reading `ctx`. When `lenient`,
/// each passes an undefined value through so that it prints as nothing.
pub(crate) fn add_document_filters(
    env: &mut Environment<'static>,
    ctx: Arc<Context>,
    lenient: bool,
) {
    let c = ctx.clone();
    env.add_filter(
        "currency",
        move |value: Value, code: Option<String>| -> Result<Value, Error> {
            if lenient && value.is_undefined() {
                return Ok(value);
            }
            Ok(Value::from(c.currency(f64::try_from(value)?, code)))
        },
    );
    let c = ctx.clone();
    env.add_filter(
        "number",
        move |value: Value, decimals: Option<i64>| -> Result<Value, Error> {
            if lenient && value.is_undefined() {
                return Ok(value);
            }
            number(f64::try_from(value)?, decimals, c.locale).map(Value::from)
        },
    );
    let c = ctx.clone();
    env.add_filter(
        "date",
        move |value: Value, format: Option<String>| -> Result<Value, Error> {
            if lenient && value.is_undefined() {
                return Ok(value);
            }
            c.date(&value, format.as_deref()).map(Value::from)
        },
    );
    let c = ctx.clone();
    env.add_filter("excel_date", move |value: Value| -> Result<Value, Error> {
        if lenient && value.is_undefined() {
            return Ok(value);
        }
        c.excel_date(&value)
    });
    env.add_filter(
        "t",
        move |key: Value, kwargs: Kwargs| -> Result<Value, Error> {
            if lenient && key.is_undefined() {
                return Ok(key);
            }
            let key = key.as_str().map_or_else(|| key.to_string(), str::to_string);
            ctx.translate(&key, &kwargs, lenient).map(Value::from)
        },
    );
}

/// Puts a render's settings into an environment made by
/// [`office_environment`], in place of the template's alone.
pub(crate) fn localize(env: &mut Environment<'static>, ctx: Context) {
    add_document_filters(env, Arc::new(ctx), false);
}

/// Turns an environment made by [`office_environment`] into one that prints
/// an undefined value, or a missing attribute of one, as nothing. The
/// filters that need a value (`date`, `currency`, `number`, `t`, `round`,
/// `abs`) pass an undefined value through instead of failing, so it prints
/// as nothing too, and a sheet cell holding one is left empty.
pub(crate) fn undefined_as_empty(env: &mut Environment<'static>, ctx: Context) {
    env.set_undefined_behavior(UndefinedBehavior::Chainable);
    env.add_test("__blank", |v: Value| v.is_none() || v.is_undefined());
    add_document_filters(env, Arc::new(ctx), true);
    env.add_filter(
        "round",
        |value: Value,
         precision: Option<i32>,
         method: Option<&str>,
         kwargs: minijinja::value::Kwargs|
         -> Result<Value, Error> {
            if value.is_undefined() {
                return Ok(value);
            }
            minijinja::filters::round(value, precision, method, kwargs)
        },
    );
    env.add_filter("abs", |value: Value| -> Result<Value, Error> {
        if value.is_undefined() {
            return Ok(value);
        }
        minijinja::filters::abs(value)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn currency_formats() {
        assert_eq!(currency(0.0, None), "0.00");
        assert_eq!(
            currency(-1234567.891, Some("USD".into())),
            "-USD 1,234,567.89"
        );
        assert_eq!(currency(999.999, Some("".into())), "1,000.00");
    }

    #[test]
    fn dates_parse_many_shapes() {
        let f = |v: Value, fmt: Option<&str>, tz: Option<&str>| date(&v, fmt, tz).unwrap();
        assert_eq!(f("2024-03-05".into(), Some("%d/%m/%Y"), None), "05/03/2024");
        assert_eq!(
            f(
                "2024-03-05T23:30:00Z".into(),
                Some("%Y-%m-%d %H:%M"),
                Some("+02:00")
            ),
            "2024-03-06 01:30"
        );
        assert_eq!(
            f("2024-03-05T10:20:30.123".into(), Some("%H:%M:%S"), None),
            "10:20:30"
        );
        assert_eq!(f(Value::from(0), None, None), "1970-01-01");
        assert_eq!(f(Value::from(86400.5), Some("%j"), None), "002");
        assert!(date(&"yesterday".into(), None, None).is_err());
        assert!(date(&"2024-03-05".into(), None, Some("Mars/Olympus")).is_err());
    }

    #[test]
    fn excel_dates_are_spreadsheet_serial_numbers() {
        let f = |v: Value, tz: Option<&str>| excel_date(&v, tz).unwrap();
        assert_eq!(f("2013-01-01".into(), None), Value::from(41275));
        assert_eq!(f("1900-03-01".into(), None), Value::from(61));
        assert_eq!(f("2024-02-29T12:00:00".into(), None), Value::from(45351.5));
        // A value with a zone lands on the day it is in the template's zone.
        assert_eq!(
            f("2024-03-05T23:00:00Z".into(), Some("+02:00")),
            Value::from(45357.0 + 1.0 / 24.0)
        );
        assert_eq!(f(Value::from(86_400 * 20_000), None), Value::from(45569));
        let early = excel_date(&"1900-02-28".into(), None).unwrap_err();
        assert!(early.to_string().contains("before 1 March 1900"), "{early}");
        let bad = excel_date(&"yesterday".into(), None).unwrap_err();
        assert!(
            bad.to_string().contains("excel_date: cannot parse"),
            "{bad}"
        );
    }

    #[test]
    fn environment_escapes_and_translates() {
        let mut settings = Settings::default();
        settings.translations.insert("hello".into(), "hallo".into());
        settings
            .translations
            .insert("hello.fr".into(), "bonjour".into());
        settings.lang = Some("fr".into());
        settings.currency = Some("EUR".into());
        let env = environment_for(&settings, "<br/>");
        let out = env
            .render_str(
                "{{ x }}|{{ 'hello' | t }}|{{ 'bye' | t }}|{{ 2 | currency }}|{{ y | safe }}",
                minijinja::context! { x => "a<b&c\nd", y => "<r/>" },
            )
            .unwrap();
        assert_eq!(out, "a&lt;b&amp;c<br/>d|bonjour|bye|2,00\u{a0}€|<r/>");
    }

    fn translated(lang: &str, source: &str, ctx: minijinja::Value) -> String {
        let mut settings = Settings::default();
        for (k, v) in [
            ("items.one", "{count} item"),
            ("items.other", "{count} items"),
            ("items.one.fr", "{count} article"),
            ("items.many.fr", "{count} d’articles"),
            ("items.other.fr", "{count} articles"),
            ("items.one.pl", "{count} pozycja"),
            ("items.few.pl", "{count} pozycje"),
            ("items.many.pl", "{count} pozycji"),
            ("hello", "Hello {name}"),
            ("hello.fr", "Bonjour {name}"),
            ("files.other", "{count} files"),
        ] {
            settings.translations.insert(k.into(), v.into());
        }
        settings.lang = (!lang.is_empty()).then(|| lang.to_string());
        let env = environment_for(&settings, "");
        env.render_str(source, ctx).unwrap()
    }

    #[test]
    fn t_picks_the_plural_form_of_the_language() {
        let src = "{% for n in ns %}{{ 'items' | t(count=n) }}|{% endfor %}";
        let ns = minijinja::context! { ns => vec![0, 1, 2, 5, 22, 1_000_000] };
        assert_eq!(
            translated("", src, ns.clone()),
            "0 items|1 item|2 items|5 items|22 items|1,000,000 items|"
        );
        assert_eq!(
            translated("fr", src, ns.clone()),
            "0 article|1 article|2 articles|5 articles|22 articles|1\u{202f}000\u{202f}000 d’articles|"
        );
        assert_eq!(
            translated("pl", src, ns),
            "0 pozycji|1 pozycja|2 pozycje|5 pozycji|22 pozycje|1\u{a0}000\u{a0}000 pozycji|"
        );
        // Only `other`, and no key at all, both still work.
        assert_eq!(
            translated(
                "",
                "{{ 'files' | t(count=1) }}|{{ 'nope' | t(count=2) }}",
                minijinja::context! {}
            ),
            "1 files|nope"
        );
        // A decimal keeps its decimals, and takes `other` in English.
        assert_eq!(
            translated("", "{{ 'items' | t(count=1.5) }}", minijinja::context! {}),
            "1.5 items"
        );
    }

    #[test]
    fn t_fills_named_values() {
        assert_eq!(
            translated(
                "fr",
                "{{ 'hello' | t(name=who) }}",
                minijinja::context! { who => "Ada" }
            ),
            "Bonjour Ada"
        );
        assert_eq!(
            translated(
                "",
                "{{ 'hello' | t(name=who) }}",
                minijinja::context! { who => "<Ada>" }
            ),
            "Hello &lt;Ada&gt;",
            "the result is escaped like any value"
        );
        let settings = Settings {
            lang: Some("en".into()),
            ..Default::default()
        };
        for bad in ["[1]", "'abc'", "'1e3'"] {
            let err = environment_for(&settings, "")
                .render_str(
                    &format!("{{{{ 'items' | t(count={bad}) }}}}"),
                    minijinja::context! {},
                )
                .unwrap_err();
            assert!(
                err.to_string().contains("count is a number"),
                "{bad}: {err}"
            );
        }
    }

    #[test]
    fn t_fills_each_placeholder_once_and_writes_numbers_plainly() {
        let mut settings = Settings::default();
        for (k, v) in [
            ("c", "© {year}, invoice {id}, {count} items"),
            ("hi", "Hi {name}, {count} new"),
            ("brace", "{{name}} is {name}; {unknown} stays"),
        ] {
            settings.translations.insert(k.into(), v.into());
        }
        let env = environment_for(&settings, "");
        let render = |src: &str, ctx| env.render_str(src, ctx).unwrap();
        // Only `count` is written as a number; a year or an id stays as it is.
        assert_eq!(
            render(
                "{{ 'c' | t(year=2026, id=100234, count=1200) }}",
                minijinja::context! {}
            ),
            "© 2026, invoice 100234, 1,200 items"
        );
        // A value that looks like a placeholder is not filled in turn.
        assert_eq!(
            render(
                "{{ 'hi' | t(name=who, count=3) }}",
                minijinja::context! { who => "{count}" }
            ),
            "Hi {count}, 3 new"
        );
        assert_eq!(
            render("{{ 'brace' | t(name='Ada') }}", minijinja::context! {}),
            "{name} is Ada; {unknown} stays"
        );
    }
}
