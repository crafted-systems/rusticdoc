//! Plural forms for `t(count=n)`, from the CLDR plural rules ICU ships.
//!
//! Each language has its own set of forms: English has `one` and `other`,
//! French adds `many` for a million and up, Polish and Russian have `one`,
//! `few`, `many` and `other`, Arabic has all six, and Japanese only `other`.
//! A translation names its forms as `key.one`, `key.few` and so on.

use fixed_decimal::Decimal;
use icu_locale_core::Locale;
use icu_plurals::{PluralCategory, PluralOperands, PluralRuleType, PluralRules};

/// Languages whose rules one thread keeps, so a loop of `t(count=n)` builds
/// them once.
const RULES_KEPT: usize = 32;

thread_local! {
    static RULES: std::cell::RefCell<std::collections::HashMap<String, std::rc::Rc<PluralRules>>> =
        Default::default();
}

/// The rules for a language tag such as `fr` or `pt-br`: English's when
/// there is no language, and CLDR's root rules, where every number is
/// `other`, for a language it has none for.
fn rules(lang: Option<&str>) -> std::rc::Rc<PluralRules> {
    let key = lang.unwrap_or("").to_ascii_lowercase();
    if let Some(found) = RULES.with_borrow(|kept| kept.get(&key).cloned()) {
        return found;
    }
    let built = std::rc::Rc::new(build(lang));
    RULES.with_borrow_mut(|kept| {
        if kept.len() >= RULES_KEPT {
            kept.clear();
        }
        kept.insert(key, built.clone());
    });
    built
}

fn build(lang: Option<&str>) -> PluralRules {
    let locale = lang
        .and_then(|l| Locale::try_from_str(l).ok())
        .unwrap_or_else(|| Locale::try_from_str("en").expect("en is a locale"));
    PluralRules::try_new(locale.into(), PluralRuleType::Cardinal.into())
        .or_else(|_| {
            PluralRules::try_new(
                Locale::try_from_str("en").expect("en is a locale").into(),
                PluralRuleType::Cardinal.into(),
            )
        })
        .expect("ICU has English plural rules")
}

/// `number` without spaces or a leading minus, as a decimal; None when it
/// is not a number as `t(count=…)` takes one, such as `3`, `1.50` or `-2`.
fn decimal(number: &str) -> Option<Decimal> {
    let digits = number.trim();
    let digits = digits.strip_prefix('-').unwrap_or(digits);
    // Decimal reads exponents too; a count is written out.
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    digits.parse().ok()
}

/// True when `number` is a number `t(count=…)` takes.
pub fn is_number(number: &str) -> bool {
    decimal(number).is_some()
}

fn name(category: PluralCategory) -> &'static str {
    match category {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    }
}

/// The plural form a number takes in a language: `one`, `few`, `other` and
/// so on. `number` is the number as written, so `1.0` keeps its decimal and
/// takes `other` in English, as CLDR says. Text that is not a number is
/// `other`.
pub fn category(lang: Option<&str>, number: &str) -> &'static str {
    match decimal(number) {
        Some(decimal) => name(rules(lang).category_for(PluralOperands::from(&decimal))),
        None => "other",
    }
}

/// Every form a language uses, `other` last, for the keys a translator fills
/// in.
pub fn categories(lang: Option<&str>) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = rules(lang)
        .categories()
        .map(name)
        .filter(|n| *n != "other")
        .collect();
    let order = ["zero", "one", "two", "few", "many"];
    found.sort_by_key(|n| order.iter().position(|o| o == n));
    found.push("other");
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_are_written_out_numbers() {
        for ok in ["3", " 1.50 ", "-2", "0.0"] {
            assert!(is_number(ok), "{ok}");
        }
        for bad in ["", "abc", "1e3", "-", "1,000", "NaN", "inf"] {
            assert!(!is_number(bad), "{bad}");
        }
        assert_eq!(category(Some("en"), "1e3"), "other");
    }

    #[test]
    fn forms_by_language() {
        assert_eq!(category(Some("en"), "1"), "one");
        assert_eq!(category(Some("en"), "2"), "other");
        assert_eq!(category(Some("en"), "1.0"), "other");
        assert_eq!(category(None, "1"), "one");
        assert_eq!(category(Some("fr"), "0"), "one");
        assert_eq!(category(Some("fr"), "1000000"), "many");
        assert_eq!(category(Some("pl"), "3"), "few");
        assert_eq!(category(Some("pl"), "5"), "many");
        assert_eq!(category(Some("pl"), "22"), "few");
        assert_eq!(category(Some("ru"), "21"), "one");
        assert_eq!(category(Some("ar"), "0"), "zero");
        assert_eq!(category(Some("ar"), "2"), "two");
        assert_eq!(category(Some("ja"), "1"), "other");
        assert_eq!(category(Some("sw"), "1"), "one");
        assert_eq!(category(Some("pt-br"), "0"), "one");
        assert_eq!(category(Some("en"), "-1"), "one");
        assert_eq!(category(Some("en"), "lots"), "other");
        // A language CLDR has no rules for gets the root's: every number is `other`.
        assert_eq!(category(Some("xx-nowhere"), "1"), "other");
    }

    #[test]
    fn forms_a_language_uses() {
        assert_eq!(categories(Some("en")), ["one", "other"]);
        assert_eq!(categories(Some("pl")), ["one", "few", "many", "other"]);
        assert_eq!(categories(Some("ja")), ["other"]);
        assert_eq!(
            categories(Some("ar")),
            ["zero", "one", "two", "few", "many", "other"]
        );
    }
}
