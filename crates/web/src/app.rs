//! The document shell, the layout and the routes.

use leptos::prelude::*;
use leptos_meta::{provide_meta_context, HashedStylesheet, MetaTags, Title};
use leptos_router::{
    components::{Route, Router, Routes, A},
    path,
};

use crate::{
    account::AccountRoute,
    balance_sheet::BalanceSheetPage,
    charts::ChartsPage,
    coverage::{CoverageActions, CoverageCount, CoveragePage},
    journal::JournalPage,
    locale::{t, t_string, use_i18n, I18nContextProvider, UseLocalesOptions},
    manual::ManualPage,
    review::{Actions, EditPage, ReviewCount, ReviewPage},
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <meta name="color-scheme" content="light dark" />
                <AutoReload options=options.clone() />
                <HashedStylesheet options=options.clone() id="leptos" />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_context(Actions::new());
    provide_context(CoverageActions::new());
    // Effects run only in the browser, once the page is live: what a browser
    // test waits for before it clicks.
    Effect::new(|| {
        if let Some(body) = document().body() {
            let _ = body.set_attribute("data-hydrated", "");
        }
    });
    view! {
        // The provider sets `<html lang>`, which hydration reads back. Until
        // there is a way to choose, the browser's languages are not asked.
        <I18nContextProvider ssr_lang_header_getter=UseLocalesOptions::default()
            .ssr_lang_header_getter(|| None)>
            <Layout />
        </I18nContextProvider>
    }
}

#[component]
fn Layout() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Title formatter=move |page: String| t_string!(i18n, app.title, page) />
        <Router>
            <header class="top">
                <nav>
                    <A href="/" exact=true>{t!(i18n, app.nav.overview)}</A>
                    <A href="/balance-sheet">{t!(i18n, app.nav.balance_sheet)}</A>
                    <A href="/journal">{t!(i18n, app.nav.journal)}</A>
                    <A href="/review">{t!(i18n, app.nav.review)} <ReviewCount /></A>
                    <A href="/entry">{t!(i18n, app.nav.entry)}</A>
                    <A href="/coverage">{t!(i18n, app.nav.coverage)} <CoverageCount /></A>
                </nav>
            </header>
            <main>
                <Routes fallback=move || view! { <p class="note">{t!(i18n, app.not_found)}</p> }>
                    <Route path=path!("/") view=ChartsPage />
                    <Route path=path!("/balance-sheet") view=BalanceSheetPage />
                    <Route path=path!("/account") view=AccountRoute />
                    <Route path=path!("/journal") view=JournalPage />
                    <Route path=path!("/review") view=ReviewPage />
                    <Route path=path!("/review/:id") view=EditPage />
                    <Route path=path!("/entry") view=ManualPage />
                    <Route path=path!("/coverage") view=CoveragePage />
                </Routes>
            </main>
        </Router>
    }
}

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}
