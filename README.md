# laravel-rust-i18n

[![crates.io](https://img.shields.io/crates/v/laravel-rust-i18n?logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-i18n)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-i18n?logo=docs.rs&label=docs.rs)](https://docs.rs/laravel-rust-i18n)
[![npm](https://img.shields.io/npm/v/%40went.tf%2Flaravel-rust-i18n?logo=npm&label=npm)](https://www.npmjs.com/package/@went.tf/laravel-rust-i18n)
[![CI](https://img.shields.io/github/actions/workflow/status/WentTheFox/laravel-rust-i18n/ci.yml?branch=main&label=CI)](https://github.com/WentTheFox/laravel-rust-i18n/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/crates/msrv/laravel-rust-i18n?label=MSRV)](https://crates.io/crates/laravel-rust-i18n)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-i18n)](LICENSE)

Laravel for Rust translates with [first-party localization](https://laravel.com/rust/docs/localization): one
`lang/<locale>.json` per language, `:name` placeholders, plurals as objects, `lang::get!` and `lang::choice!`. This package
adds what the framework leaves to the application:

- **[`laravel-rust-i18n`](https://crates.io/crates/laravel-rust-i18n)** (Rust crate): localized URLs (path, domain or query),
  sharing translations with the frontend, and converters from Laravel PHP language files and from this package's earlier
  ICU format.
- **[`@went.tf/laravel-rust-i18n`](https://www.npmjs.com/package/@went.tf/laravel-rust-i18n)** (npm package): formats the
  shared messages in the browser the way the server does, with rich-text tags, a Vue and React `<Trans>` component and an
  Inertia adapter. See [js/README.md](js/README.md).

> [!NOTE]
> Up to 0.9 this package was a translator of its own, built on ICU MessageFormat. See
> [upgrading from 0.9](#upgrading-from-09).

## In a Laravel for Rust app

```toml
laravel-rust = "0.5"
laravel-rust-i18n = { version = "0.10", features = ["laravel"] }
```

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

### Localized URLs

Languages are `(URL code, locale)` pairs. Three URL strategies are available:

- **Path** (the default): `/de/settings`. An unlocalized GET redirects to the remembered, browser or fallback language;
  outdated spellings redirect to their current URL code; non-GET requests are not redirected and use `Accept-Language`.
- **Domains**: `.domains(&[("example.com", "en"), ("de.example.com", "de"), ("example.hu", "hu")])` maps exact hostnames
  to languages (case-insensitively). The first host for a language is canonical: GET on another host for that language
  redirects to it, while writes apply the language without redirecting.
- **Query**: `.query("hl")` reads `?hl=de`, canonicalizes outdated values on GET, and remembers the chosen language.

`LocalizedRoutes` calls the framework's `lang::set_locale`, so everything that translates afterwards is in the URL's
language. `url_locale()` is the URL's language code. The choice is remembered in the session (`with_session_key` changes the
key) and `ignored_segments` are left completely untouched. A browser's language is negotiated among the listed languages
(`preferred_key`), whatever other `lang` files there are.

### Sharing translations with Inertia

Give the keys you share a namespace, such as `nav.home` and `profile.title`, then share the namespaces a page needs:

```rust
use laravel::lang;
use laravel_rust_i18n::laravel::translations;

props! {
    "locale" => lang::locale(),
    "translations" => translations(&["nav", "profile"]),
}
```

`translations(&["*"])` shares every message. A message the current language lacks is filled in from the broader locales
(`pt_BR` reads `pt`) and then `APP_FALLBACK_LOCALE`, as the framework does; a plural filled in this way carries its
language, so the browser picks its form by the right rules. `translations_in` and `get_in` are for a language other than the
current one. Only the application's `lang` directory is read, not the translations packages register.

Without the `laravel` feature, `Catalogs` does the same in any app.

## Converting language files

```sh
cargo install laravel-rust-i18n
```

### From Laravel

```sh
laravel-rust-i18n convert ../laravel-app/lang lang
```

Adds `lang/<locale>/<file>.php` to `lang/<locale>.json`, keyed `file.key`:

| Laravel | Framework |
| --- | --- |
| `Hello :name` | unchanged |
| `:count day\|:count days` | `{"one": ":count day", "other": ":count days"}` |
| `{0} none\|{1} one\|[2,*] :count many` | `{"=0": "none", "=1": "one", "other": ":count many"}` |
| `<0>link</0>`, `<0/>` | `<t0>link</t0>`, `<t0></t0>` |

The messages of `validation`, `auth`, `passwords` and `pagination` are keyed by their English text, which is how the
framework looks up its own (`--english-keys` changes which files). Languages with three or more plural forms use a
per-language rule in Laravel; the converter maps each form to its CLDR category and reports what it could not convert.
`--strict` then exits with status 1. Messages already in `<locale>.json` are kept unless you pass `--overwrite`. Only literal
PHP arrays are read.

### Upgrading from 0.9

The crate no longer translates: replace `__`, `trans`, `trans_choice`, `locale`, `set_locale` and `SetLocale` with the
framework's `lang` functions, and `namespaces` with `translations`. Validation messages are the framework's job too. Then
rewrite the files:

```sh
laravel-rust-i18n upgrade lang
```

This merges `lang/<locale>/*.json` into `lang/<locale>.json`: `{name}` becomes `:name`, ICU plurals become plural objects,
`one|many` strings too, and `validation` messages get the framework's English sentences as keys. ICU `select`, ordinals and
number or date formatting have no counterpart and are reported. The directories stay; delete them once you have checked the
result, and move any other file out of `lang/`, since the framework reads every `lang/*.json` as a language.

## Crowdin

Crowdin reads a plural object of a JSON file as unrelated strings, one for each category. It does understand the plurals of
Android string resources, showing translators one string with the forms their language uses. So give Crowdin two files per
language:

```sh
laravel-rust-i18n crowdin split lang crowdin   # before uploading
laravel-rust-i18n crowdin merge crowdin lang   # after downloading
```

`split` writes the plain messages to `crowdin/<locale>.json` and the plurals to `crowdin/<locale>.xml`. `merge` writes
`lang/<locale>.json` from both, leaving the source language alone and leaving out plurals nobody has translated. A plural
is a message the source language (`--source-locale`) has as an object; it only needs the forms that language uses. `=N`
forms have no Android counterpart and are reported.

`lang/` stays what you edit, so `crowdin/` can be ignored by Git.

```yaml
files:
    - source: /crowdin/en.json
      translation: /crowdin/%two_letters_code%.json
    - source: /crowdin/en.xml
      translation: /crowdin/%two_letters_code%.xml
      type: android
```

Underscored codes (`pt_BR`) need a language mapping, because Crowdin's `%two_letters_code%` drops the region. To upload
the translations you already have, run `split` and then the Crowdin CLI's `upload translations`.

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

- [Laravel](https://github.com/laravel/framework) and [Laravel for Rust](https://github.com/laravel/rust-framework) (MIT,
  Taylor Otwell and contributors), whose localization this follows. The converter's mapping of plural forms is derived from
  [`MessageSelector::getPluralIndex`](https://github.com/laravel/framework/blob/HEAD/src/Illuminate/Translation/MessageSelector.php),
  which Laravel in turn derived from [Zend Framework](https://framework.zend.com/license) (New BSD, Zend Technologies).
- [ICU4X](https://github.com/unicode-org/icu4x) by the Unicode Consortium, which provides the CLDR plural rules.

The libraries behind the npm package are credited in [its README](js/README.md#credits).

## A note to the Laravel team

This is an independent community package, not affiliated with or endorsed by Laravel. If the Laravel maintainers would like
the `laravel-rust-i18n` name on crates.io, for a first-party package or for anything else, I will gladly hand it over. Just
[open an issue](https://github.com/WentTheFox/laravel-rust-i18n/issues).

## Licence

MIT
