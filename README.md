# laravel-rust-i18n

[![crates.io](https://img.shields.io/crates/v/laravel-rust-i18n?logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-i18n)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-i18n?logo=docs.rs&label=docs.rs)](https://docs.rs/laravel-rust-i18n)
[![npm](https://img.shields.io/npm/v/%40went.tf%2Flaravel-rust-i18n?logo=npm&label=npm)](https://www.npmjs.com/package/@went.tf/laravel-rust-i18n)
[![CI](https://img.shields.io/github/actions/workflow/status/WentTheFox/laravel-rust-i18n/ci.yml?branch=main&label=CI)](https://github.com/WentTheFox/laravel-rust-i18n/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/crates/msrv/laravel-rust-i18n?label=MSRV)](https://crates.io/crates/laravel-rust-i18n)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-i18n)](LICENSE)

> [!IMPORTANT]
> Laravel for Rust has merged first-party localization ([laravel/rust-framework#309](https://github.com/laravel/rust-framework/pull/309)),
> which is not in a framework release yet. Once it is, the plan is to narrow this package to what the framework does not do
> rather than compete with it.
>
> - **The framework uses a different message format:** `:name` placeholders, and plurals as objects keyed by CLDR category
>   (`{"one": "...", "other": "..."}`), not ICU MessageFormat. If you are starting a new app and do not need ICU `select`,
>   ordinals or number and date formatting, consider waiting for the framework's version.
> - **Not covered by the framework as merged:** localized URLs, converting PHP language files, sharing translations with
>   the frontend, and ICU MessageFormat.
> - **Using this crate today:** its `laravel` feature requires `laravel-rust` 0.3.

ICU MessageFormat localization for [Laravel for Rust](https://laravel.com/rust) applications, in two halves that share one
file format:

- **[`laravel-rust-i18n`](https://crates.io/crates/laravel-rust-i18n)** (Rust crate): loads `lang/<locale>/<namespace>.json` (or all of a locale's namespaces from one `lang/<locale>/_index.json`), picks a locale from `Accept-Language`,
  translates keys with ICU MessageFormat (CLDR plurals, select, ordinals, number/date/time and skeletons), and shares whole
  namespaces with the frontend. It also ships a converter for Laravel PHP language files. It does not depend on the framework
  unless you turn on the `laravel` feature, so it works in any Axum app.
- **[`@went.tf/laravel-rust-i18n`](https://www.npmjs.com/package/@went.tf/laravel-rust-i18n)** (npm package): formats the shared messages in the browser, with rich-text tags, a Vue
  `<Trans>` component and an Inertia adapter.

## Plurals are ICU

Messages are [ICU MessageFormat](https://unicode-org.github.io/icu/userguide/format_parse/messages/):

```json
{
    "greeting": "Hello {name}",
    "files": "{count, plural, =0 {No files} one {# file} other {# files}}",
    "terms": "Read the <t1>terms</t1> first"
}
```

This is the one place where this package deliberately does not do it the Laravel way, and that is not going to change. There is
no support for `:count apple|:count apples`, including as an option or a compatibility mode. In the pipe syntax nothing says
which form is which: a form means "index 2 according to a per-language table", which the server and the browser each have to
carry and agree on and a translator has to know by heart, and there is no way to write a message with two counts. ICU names
the categories and both sides take them from CLDR.

Everything around that is as Laravel-like as it can be: `__`, `trans`, `trans_choice`, `lang/<locale>.json`, `APP_LOCALE`. Existing
Laravel plurals are [converted](#converting-laravel-language-files) once.

## Rust

```rust
use laravel_rust_i18n::Translator;

let translator = Translator::load("lang");

let locale = translator.resolve_locale(Some("pt-BR,pt;q=0.9,en;q=0.5")); // "pt_BR" if lang/pt_BR exists
let text = translator.trans(locale, "profile.greeting", &[("name", "Fox")]);
let files = translator.trans_choice(locale, "profile.files", 3, &[]);
```

This part does not depend on the framework.

### Where messages live

| File | Keys |
| --- | --- |
| `lang/<locale>/profile.json` | dotted, under the file's name: `profile.apiKeys.none` |
| `lang/<locale>/_index.json` | dotted, with the namespaces as its top-level keys; a namespace's own file wins |
| `lang/<locale>.json` | whole strings: `"Welcome back, {name}!"`. Shared with the frontend as the namespace `*` |

Files from a Laravel app can stay as they are. In a `lang/<locale>.json`, entries with `:name` placeholders are read as `{name}`.
PHP files are read on request, with `Translator::with_php_files()` (or `I18nServiceProvider::new().with_php_files()`), for the
namespaces no JSON file has. Laravel's `\|` plurals are left out of both and logged.

A locale falls back to English (change it with `with_default_locale`) for any message it lacks, and a key without any
translation is formatted as the message itself. Once there are namespaced files, only locales that have some are negotiated, so a
leftover `lang/ta.json` does not make Tamil available. `resolve_locale` honours `q` weights, ignores case, and tries `pt-BR` as `pt_BR`
before `pt`.

The server formats the ICU MessageFormat syntax with FormatJS's Rust runtime (backed by ICU4X): `{name}`, `{n, plural, …}`
(with `=N`, `offset:` and CLDR categories), `{value, select, …}`, `{n, selectordinal, …}`, `{n, number, …}` (named styles
and `::` skeletons), `{value, date, …}`, `{value, time, …}`, nested arguments, `#` and `'` quoting. Arguments are passed as
strings; values that parse as numbers are treated as numbers (and dates/times as Unix epoch milliseconds). Anything that cannot
be parsed or formatted is returned as written, so a bad translation is visible instead of fatal. Rich-text tags are passed
through for the frontend to fill in.

### Sharing translations with Inertia

```rust
props! {
    "locale" => locale,
    "translations" => translator.namespaces(locale, &["global", "profile", "*"]),
}
```

In a Laravel for Rust app with [the current locale](#the-current-locale) set, that is
`laravel_rust_i18n::laravel::namespaces(&["global", "profile", "*"])`.

## In a Laravel for Rust app

```toml
laravel-rust-i18n = { version = "0.7", features = ["laravel"] }
```

```rust
use laravel_rust_i18n::laravel::{I18nServiceProvider, SetLocale};

Application::configure()
    .with_providers(|providers| {
        providers.add(I18nServiceProvider::new());
    })
    .with_middleware(|middleware, _| {
        middleware.web(|web| {
            web.append(SetLocale); // from Accept-Language; or call `set_locale` yourself
        });
    })
```

### The current locale

```rust
use laravel_rust_i18n::laravel::{__, locale, set_locale, trans_choice};

set_locale("de");

__("profile.greeting", &[("name", "Fox")]);
__("Welcome back, {name}!", &[("name", "Fox")]);
trans_choice("profile.files", 3, &[]);
locale(); // "de"
```

The locale belongs to the request, command or job, so concurrent requests never share it, and a queued job starts in the locale
of the code that dispatched it. Until something sets it, it is `APP_LOCALE`; `APP_FALLBACK_LOCALE` is the locale that fills in for
missing messages. Both default to `en`.

### Localized URLs

Register how the application's URLs carry a language, then apply it with `LocalizedRoutes` after the session middleware:

```rust
use laravel_rust_i18n::laravel::{I18nServiceProvider, LocalizedRoutes, LocaleRouting};

const LANGUAGES: &[(&str, &str)] = &[("en", "en"), ("de", "de"), ("pt-BR", "pt_BR")];
const ALIASES: &[(&str, &str)] = &[("pt_BR", "pt-BR")];

let routing = LocaleRouting::new(LANGUAGES)
    .with_aliases(ALIASES)
    .with_ignored_segments(&["frontend", "status"])
    .with_fallback("en");

Application::configure()
    .with_providers(|providers| {
        providers.add(I18nServiceProvider::new().with_locale_routing(routing));
    })
    .with_middleware(|middleware, _| {
        middleware.web(|web| {
            web.append(LocalizedRoutes);
        });
    });
```

Languages are `(URL code, catalog locale)` pairs. Three URL strategies are available:

- **Path** (the default): `/de/settings`. An unlocalized GET redirects to the remembered, browser or fallback language;
  outdated spellings redirect to their current URL code; non-GET requests are not redirected and use `Accept-Language`.
- **Domains**: `.domains(&[("example.com", "en"), ("de.example.com", "de"), ("example.hu", "hu")])` maps exact hostnames
  to languages (case-insensitively). The first host for a language is canonical: GET on another host for that language
  redirects to it, while writes apply the language without redirecting. Subdomains are just one way to fill the map.
- **Query**: `.query("hl")` reads `?hl=de`, canonicalizes outdated values on GET, and remembers the chosen language.

The middleware sets the catalog locale (and `url_locale()`, the URL's language code) and remembers it in the session
(`with_session_key` changes the key). `ignored_segments` are left completely untouched. Path-style redirects preserve the
query string.

### Validation messages

The provider translates validation errors, in JSON responses and in the errors flashed back to a form. Add the messages you want
to `lang/<locale>/validation.json`, keyed by rule, with the field as `{attribute}` and the rule's own values by their Laravel
names (`{min}`, `{max}`, `{other}`, `{values}`…):

```json
{
    "required": "Поле {attribute} обязательно.",
    "min_length": "Поле {attribute} должно содержать не менее {min, plural, one {# символа} other {# символов}}.",
    "more_errors": "(и ещё {count, plural, one {# ошибка} few {# ошибки} other {# ошибок}})",
    "attributes": { "email": "электронная почта" }
}
```

A rule without a message keeps the framework's English one. Your own messages (from `invalid!` or `Rule::message`) are translated
as whole strings from `lang/<locale>.json`.

The framework has no hook for wording its messages, so this works by recognizing them. The templates it recognizes are those of
Laravel for Rust 0.3.

### In templates

With the `minijinja` feature:

```html
<html lang="{{ locale() }}">
<h1>{{ __("profile.greeting", name=user.name) }}</h1>
<p>{{ trans_choice("profile.files", files|length) }}</p>
```

### Translations from a package

A crate can ship its own messages under its name, and the application overrides any of them in
`lang/vendor/<package>/<locale>/<namespace>.json`:

```rust
I18nServiceProvider::new().with_package("billing", &[
    ("en", "invoice", include_str!("../lang/en/invoice.json")),
    ("de", "invoice", include_str!("../lang/de/invoice.json")),
])

__("billing::invoice.paid", &[]);
```

## Frontend

Using the messages in Vue, React or plain TypeScript, typed keys and validating translations in CI are documented with the npm
package: [js/README.md](js/README.md).

## Converting Laravel language files

```sh
cargo install laravel-rust-i18n
laravel-rust-i18n convert lang lang-json --skip validation,auth,passwords,pagination
```

Converts `lang/<locale>/<file>.php` to `<locale>/<file>.json`, keeping the key order:

| Laravel | ICU |
| --- | --- |
| `Hello :name` | `Hello {name}` |
| `:count day\|:count days` | `{count, plural, one {# day} other {# days}}` |
| `{0} none\|{1} one\|[2,*] :count many` | `{count, plural, =0 {none} =1 {one} other {# many}}` |
| `<0>link</0>`, `<0/>` | `<t0>link</t0>`, `<t0></t0>` |
| literal `{`, `}` | quoted (`'{'`) |

Languages with three or more plural forms (Russian, Polish, Arabic…) use a per-language rule in Laravel; the converter maps
each form to the CLDR category it corresponds to, using the rules of `MessageSelector::getPluralIndex`. It prints a warning
for everything it could not convert faithfully, and exits with status 1 under `--strict`:

- a language needs plural categories that the translation's forms do not cover (a Hebrew message with no dual form),
- more forms than it has a mapping for (Welsh),
- tags that do not pair up, which is a typo in the translation and would not render,
- `:Name`, which capitalizes in Laravel and cannot in ICU.

Existing JSON files are kept unless you pass `--overwrite`. Only literal PHP arrays are read (strings, nested arrays,
integer keys); concatenation, variables and function calls are reported with the line number.

## Crowdin

The JSON files can be uploaded as-is. Point the config at them with `preserve_hierarchy: true`:

```yaml
files:
    - source: /lang/en/*.json
      translation: /lang/%two_letters_code%/%original_file_name%
```

Underscored codes (`pt_BR`) need a language mapping, because Crowdin's `%two_letters_code%` drops the region.

## Contributing

Commits follow [Conventional Commits](https://www.conventionalcommits.org), because releases are made from them. The repository
squash-merges, so the **pull request title** is what counts and is linted:

| Title | Effect on the next release |
| --- | --- |
| `fix: keep tag order in converted messages` | patch |
| `feat(convert): map Welsh plural forms` | minor |
| `feat!: rename Translator::load` (or a `BREAKING CHANGE:` footer) | minor while below 1.0, major after |
| `docs:`, `test:`, `refactor:`, `ci:`, `chore:`, `build:`, `perf:` | none on their own |

To lint your own commit messages locally, run `pnpm install` once and `git config core.hooksPath .githooks`.

## Releasing

Releases are made from `main` and need no manual version bump:

1. [release-please](https://github.com/googleapis/release-please) keeps a release pull request open that bumps `Cargo.toml`,
   `Cargo.lock` and `js/package.json` to one shared version and writes `CHANGELOG.md`.
2. Merging it tags `vX.Y.Z` and creates the GitHub release.
3. The same workflow run then publishes the crate and the npm package, through trusted publishing and only if that version is
   not on the registry yet.

## Credits

This package stands on other people's work:

- [Laravel](https://github.com/laravel/framework) (MIT, Taylor Otwell and contributors), whose localization this follows: the
  `lang/` directory, namespaced dot keys and locale fallback. The converter's mapping of plural forms is derived from the rules in
  [`MessageSelector::getPluralIndex`](https://github.com/laravel/framework/blob/HEAD/src/Illuminate/Translation/MessageSelector.php),
  which Laravel in turn derived from [Zend Framework](https://framework.zend.com/license) (New BSD, Zend Technologies).
- [FormatJS](https://github.com/formatjs/formatjs): its Rust `formatjs_icu_messageformat` formats messages on the server and its
  JavaScript `intl-messageformat` formats them in the browser, so both halves parse the same ICU MessageFormat syntax.
- [ICU4X](https://github.com/unicode-org/icu4x) by the Unicode Consortium, which provides the CLDR plural rules, number
  formatting, date/time formatting and locale handling on the Rust side.

The libraries behind the npm package are credited in [its README](js/README.md#credits).

## A note to the Laravel team

This is an independent community package, not affiliated with or endorsed by Laravel. If the Laravel maintainers would like
the `laravel-rust-i18n` name on crates.io, for a first-party package or for anything else, I will gladly hand it over. Just
[open an issue](https://github.com/WentTheFox/laravel-rust-i18n/issues).

## Licence

MIT
