//! The locale files agree: each holds the default's keys, and each text names
//! the same placeholders as the default's.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use web::locale::{I18nLocaleTrait, Locale};

/// Every text in `locale`'s file by dotted key, with the placeholders it names.
fn texts(locale: Locale) -> BTreeMap<String, BTreeSet<String>> {
    let path = format!("{}/locales/{}.json", env!("CARGO_MANIFEST_DIR"), locale.as_str());
    let file = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut out = BTreeMap::new();
    flatten("", &serde_json::from_str(&file).unwrap(), &mut out);
    out
}

fn flatten(prefix: &str, value: &Value, out: &mut BTreeMap<String, BTreeSet<String>>) {
    match value {
        Value::Object(map) => map.iter().for_each(|(key, value)| match prefix.is_empty() {
            true => flatten(key, value, out),
            false => flatten(&format!("{prefix}.{key}"), value, out),
        }),
        Value::String(text) => {
            out.insert(prefix.to_owned(), placeholders(text));
        }
        other => panic!("{prefix}: not text or a group: {other}"),
    }
}

/// The names between `{{` and `}}`.
fn placeholders(text: &str) -> BTreeSet<String> {
    text.split("{{")
        .skip(1)
        .filter_map(|rest| rest.split_once("}}"))
        .map(|(name, _)| name.trim().to_owned())
        .collect()
}

#[test]
fn taiwanese_is_the_default() {
    assert_eq!(Locale::default(), Locale::nan_Hant_TW);
}

#[test]
fn every_locale_has_the_defaults_keys_and_placeholders() {
    let default = texts(Locale::default());
    for locale in Locale::get_all() {
        assert_eq!(texts(*locale), default, "{}", locale.as_str());
    }
}

#[test]
fn a_placeholder_is_named_between_braces() {
    assert_eq!(
        placeholders("{{ page }} · {{count}}"),
        BTreeSet::from(["page".into(), "count".into()])
    );
    assert!(placeholders("{ page }").is_empty());
}
