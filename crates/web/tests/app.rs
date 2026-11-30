//! The layout every page shares, in the default locale: the document's
//! language, the title's frame and the nav.

mod common;

use common::{
    page::{position, visible, Site},
    sample::ledger,
};
use web::locale::{td_string, I18nLocaleTrait, Locale};

#[tokio::test]
async fn a_page_has_the_default_locales_language_title_and_nav() {
    let html = Site::serving(ledger).await.page("/journal").await;
    let locale = Locale::default();
    assert!(html.contains(&format!(r#"<html lang="{}""#, locale.as_str())), "{html}");
    let frame = td_string!(locale, app.title, page = "");
    assert!(html.contains(&format!("{frame}</title>")), "{html}");
    let text = visible(&html);
    for label in [
        td_string!(locale, app.nav.overview),
        td_string!(locale, app.nav.balance_sheet),
        td_string!(locale, app.nav.journal),
        td_string!(locale, app.nav.review),
        td_string!(locale, app.nav.entry),
        td_string!(locale, app.nav.coverage),
    ] {
        position(&text, label);
    }
}
