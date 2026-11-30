//! The locale files agree: each holds the default's keys, and each text names
//! the same placeholders as the default's. Plural forms count as one key, since
//! languages differ in which forms they have.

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
            out.entry(plural_base(prefix).to_owned()).or_default().extend(placeholders(text));
        }
        other => panic!("{prefix}: not text or a group: {other}"),
    }
}

/// `entry` for `entry_one` or `entry_other`; any other key as it is.
fn plural_base(key: &str) -> &str {
    const FORMS: [&str; 6] = ["_zero", "_one", "_two", "_few", "_many", "_other"];
    FORMS.iter().find_map(|form| key.strip_suffix(form)).unwrap_or(key)
}

/// Variables, `{{ name }}` or `{{ name, formatter }}`, and components,
/// `<name>…</name>` or `<name/>`, the latter as `<name>`.
fn placeholders(text: &str) -> BTreeSet<String> {
    let variables = text
        .split("{{")
        .skip(1)
        .filter_map(|rest| rest.split_once("}}"))
        .filter_map(|(inside, _)| inside.split(',').next())
        .map(|name| name.trim().to_owned());
    let components = text
        .split('<')
        .skip(1)
        .filter(|rest| !rest.starts_with('/'))
        .filter_map(|rest| rest.split_once(['>', '/', ' ']))
        .filter(|(name, _)| !name.is_empty())
        .map(|(name, _)| format!("<{name}>"));
    variables.chain(components).collect()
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
fn placeholders_are_variables_and_components() {
    let names = |list: &[&str]| list.iter().map(|n| n.to_string()).collect::<BTreeSet<_>>();
    assert_eq!(placeholders("{{ page }} · {{count, number}}"), names(&["page", "count"]));
    assert_eq!(placeholders("<b>{{ name }}</b><br/> a < b"), names(&["name", "<b>", "<br>"]));
    assert!(placeholders("{ page }").is_empty());
}

#[test]
fn plural_forms_share_one_key() {
    assert_eq!(plural_base("journal.entry_one"), "journal.entry");
    assert_eq!(plural_base("journal.entry_other"), "journal.entry");
    assert_eq!(plural_base("app.nav.balance_sheet"), "app.nav.balance_sheet");
}
