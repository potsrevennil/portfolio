# Interface text and locales

The web UI's words live in locale files, one per language.
`crates/web/build.rs` turns them into typed keys with
[`leptos_i18n`](https://github.com/Baptistemontan/leptos_i18n), and
`web::locale` re-exports the result. Rust code names a key, never the words.

| Locale      | File                                | Role                   |
| ----------- | ----------------------------------- | ---------------------- |
| `und-taigi` | `crates/web/locales/und-taigi.json` | Taiwanese, the default |
| `en`        | `crates/web/locales/en.json`        | English                |

The owner chose `und-taigi`: `leptos_i18n`'s ICU parser takes only two- or
three-letter language subtags, so a bare `taigi` fails. In Rust it is `Locale::und_taigi`. `<html lang>` is a
separate, standard tag, `Locale::html_lang`: `zh-Hant-TW` for Taiwanese, since
browsers pick Han glyph forms and fonts by it.

The page is always Taiwanese for now. `app.rs` uses the library's
`I18nSubContextProvider` with the locale fixed: it reads neither
`Accept-Language` nor a cookie, and leaves `<html lang>` to `Layout`. (The full
`I18nContextProvider` would write the locale's own name there and read it back
on hydration.) Choosing English is a later change.

## Keys

- The top level is the source file that shows the text: `app` for `app.rs`,
  `coverage` for `coverage/*`, `review` for `review.rs`.
- Below it, name what the text *is*, in `snake_case`: `app.nav.journal`,
  `app.not_found`. Never name it after its wording, which changes.
- A typed enum gets one group, one key per variant:
  `review.suggestion.waiting`, `review.suggestion.moved`. A variant with a
  guard on its arm (two readings) gets a key per reading.
- Both files hold the same keys and placeholders (variables and
  `<components>`); plural forms count as one key. The build only
  warns about a missing key and shows the default's words instead, so
  `tests/locale.rs` is the check that fails.
- Don't end a key in `_zero`, `_one`, `_two`, `_few`, `_many` or `_other`
  unless it is a plural form (below): the parser reads that suffix as one.
- Taiwanese wording comes from the owner. Mark a word you are unsure of in
  the PR and ask; never invent one.

## Sentences

Write a whole sentence with named placeholders, never pieces glued in Rust, so
each language can put the parts where its grammar wants them:

```json
"title": "{{ page }} · 帳簿"
```

```rust
let i18n = use_i18n();
view! { <A href="/journal">{t!(i18n, app.nav.journal)}</A> }
// Where a String is needed (the page title):
t_string!(i18n, app.title, page)
```

`t!` follows the locale reactively and is what a view uses. A placeholder is
checked at compile time: a missing or misspelt argument does not build.
Figures go in already formatted (`Money`'s `Display` in `model.rs`), so the
locale never formats numbers.

Count-dependent wording (English "1 entry" / "2 entries") uses
`leptos_i18n`'s plural keys (`entry_one`, `entry_other`, called with
`count = …`). With the first one, turn on its `plurals` feature together with
`icu_compiled_data`, which `default-features = false` leaves off. Taiwanese has
no plural forms, so its file gives only `_other`.

## Typed errors and problems

A refusal or an import problem stays a typed value until the page shows it;
its words never cross the wire. Shapes already in the tree:
`db::bill_split::Refusal` and `db::import_run::Suggestion`.

1. Give the view model a serde enum with the variants a page shows and their
   data as display-ready strings (labels, formatted amounts). Build it from
   the `db` type with `From`, on the server.
2. Show it with one component in `web` that matches every variant to its key:

   ```rust
   match refusal {
       Refusal::Held { split } => t!(i18n, split.refusal.held, split),
       Refusal::EmptyName => t!(i18n, split.refusal.empty_name),
       …
   }
   ```

   The match is exhaustive, so a new variant does not build until it has a
   key, and the key does not build until both files have it.
3. A server function that refuses returns that enum as its error type
   (`Result<T, E>` with `E: FromServerFnError`), not a `String`. A `Display`
   impl on the `db` type stays as the log and CLI wording only.

## Tests

Tests take the expected words from the locale, so a wording change in the
locale file never breaks one:

```rust
use web::locale::{td_string, Locale};
let journal = td_string!(Locale::default(), app.nav.journal);
position(&visible(&html), journal);
```

A test about a typed error matches the variant, not its words. Use a literal
only for data the fixture itself wrote, such as an account label.

## What stays out

- Account labels from `mapping.toml`'s `[display]`, payees, narrations and
  other ledger data. They are shown as they are.
- Securities headings (tickers, company names, metrics) may be English in
  both files: the owner allows English there.

## Moving a page

1. Add its keys to both files, Taiwanese from the existing string as it is.
2. Replace each literal with `t!`, and `format!` sentences with a placeholder
   key; move server-rendered words (`queue.rs`'s `said`) to a typed value
   shown by a component, as above.
3. Change the page's tests to take words from the locale.
4. `cargo test -p web`, the browser journeys, and a look at the page.
