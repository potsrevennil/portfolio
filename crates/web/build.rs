//! Generates `crate::locale`'s `i18n` module from `locales/*.json`; see
//! docs/locale.md. Taiwanese first: it is the default.

use std::path::PathBuf;

use leptos_i18n_build::{options::CodegenOptions, Config, ParseOptions, TranslationsInfos};

fn main() {
    let config = Config::new("nan-Hant-TW")
        .and_then(|config| config.add_locale("en"))
        .expect("locale tags")
        // Placeholders in `t_string!`, for text that must be a String (titles).
        .parse_options(ParseOptions::default().interpolate_display(true));
    let translations = TranslationsInfos::parse(config).expect("locales/*.json");
    translations.rerun_if_locales_changed();
    translations.emit_diagnostics();
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    // Generated code is not ours to lint; the workspace denies some of its shapes.
    let allow = "#![allow(clippy::all, clippy::pedantic)]".parse().expect("attributes");
    let options = CodegenOptions::new().top_level_attributes(Some(allow));
    translations
        .generate_i18n_module_with_options(out.join("i18n"), options)
        .expect("the i18n module");
}
