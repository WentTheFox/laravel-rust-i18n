# Changelog

## [0.11.0](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.10.0...v0.11.0) (2026-12-24)


### Features

* **crowdin:** send plurals to Crowdin as Android resources ([4c0c23c](https://github.com/WentTheFox/laravel-rust-i18n/commit/4c0c23cd1a2d018246f450ff6ec551ce514e3699))

## [0.10.0](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.9.0...v0.10.0) (2026-12-24)


### ⚠ BREAKING CHANGES

* `Translator`, `format`, `__`, `trans`, `trans_choice`, `locale`, `set_locale`, `SetLocale`, the validation messages, package translations, PHP file reading and the `minijinja` feature are gone; use `laravel::lang`. `namespaces` is now `translations` over a flat `lang/<locale>.json`. The `laravel` feature requires laravel-rust 0.5. Messages use `:name` placeholders and plural objects instead of ICU MessageFormat, on both the server and in the npm package, whose `findInvalidMessages` no longer takes a locale. Run `laravel-rust-i18n upgrade lang` to rewrite files.

### Features

* build on the framework's localization ([899039a](https://github.com/WentTheFox/laravel-rust-i18n/commit/899039abba60eca7ee5b4a762f36fefb0e03d5ff))


### Bug Fixes

* negotiate a browser's language among the ones offered in URLs ([3da970f](https://github.com/WentTheFox/laravel-rust-i18n/commit/3da970faa384abab4fb9907e74bc5fdc007cf207))

## [0.9.0](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.8.0...v0.9.0) (2026-12-19)


### Features

* localize URLs by path prefix, domain or query parameter ([fb515a1](https://github.com/WentTheFox/laravel-rust-i18n/commit/fb515a1bbb2dacf9c239f01e0d19f624ba48fd77))

## [0.8.0](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.7.1...v0.8.0) (2026-12-19)


### ⚠ BREAKING CHANGES

* requires Rust 1.92 (previously 1.88).

### Features

* format the full ICU MessageFormat syntax ([d70f325](https://github.com/WentTheFox/laravel-rust-i18n/commit/d70f3251e32d15846b42d5aa84c0760466fc74fc))

## [0.7.1](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.7.0...v0.7.1) (2026-12-16)


### Bug Fixes

* keep an untranslated rule from using the message of a looser one ([cc9c894](https://github.com/WentTheFox/laravel-rust-i18n/commit/cc9c894cc1c0806966e1262577fd469c59174439))

## [0.7.0](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.6.2...v0.7.0) (2026-12-16)


### Features

* Laravel-style helpers, request locale and validation messages ([6694941](https://github.com/WentTheFox/laravel-rust-i18n/commit/6694941f6ec4fd837dc83a698c26b3933b47eaa5))

## [0.6.2](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.6.1...v0.6.2) (2026-12-16)


### Bug Fixes

* credit the projects this package builds on ([a021e2a](https://github.com/WentTheFox/laravel-rust-i18n/commit/a021e2a717cefe03f34c1441e7751c04c69ac3e8))

## [0.6.1](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.6.0...v0.6.1) (2026-12-16)


### Bug Fixes

* document the npm package in its own readme ([2e91a30](https://github.com/WentTheFox/laravel-rust-i18n/commit/2e91a30d2d7d53cb565910b7fe006451681975b3))

## [0.6.0](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.5.0...v0.6.0) (2026-12-16)


### ⚠ BREAKING CHANGES

* the `laravel` feature now needs laravel-rust 0.3; apps on 0.1 or 0.2 should stay on the previous release.

### Features

* require Laravel for Rust 0.3 ([bf3e1d2](https://github.com/WentTheFox/laravel-rust-i18n/commit/bf3e1d2a69fe8b02b4e394738a815ce6dfb095c3))

## [0.5.0](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.4.1...v0.5.0) (2026-12-02)


### Features

* add languageTag and a tag() on the translator for BCP 47 tags ([35da4ac](https://github.com/WentTheFox/laravel-rust-i18n/commit/35da4ac38cff3864852912eef84222ed5f439a00))
* add Translator::language_tag for BCP 47 tags ([fdece69](https://github.com/WentTheFox/laravel-rust-i18n/commit/fdece69a89b1410a047608110a98a60d73ee174e))

## [0.4.1](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.4.0...v0.4.1) (2026-12-02)


### Bug Fixes

* **vue:** load the $t type from the Inertia entry point ([adbdd9f](https://github.com/WentTheFox/laravel-rust-i18n/commit/adbdd9fc05acefc29888f950bdaf8c64fcedd6b0))

## [0.4.0](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.3.0...v0.4.0) (2026-12-02)


### Features

* check translation keys at build time with a registered catalog ([cdcccca](https://github.com/WentTheFox/laravel-rust-i18n/commit/cdcccca882c17e74738678a06a45cfe19e0121d9))

## [0.3.0](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.2.0...v0.3.0) (2026-12-02)


### Features

* **vue:** add an i18nPlugin that installs $t in every template ([d2714c3](https://github.com/WentTheFox/laravel-rust-i18n/commit/d2714c340ad67a8a6939df63cebb501a4842a5d9))

## [0.2.0](https://github.com/WentTheFox/laravel-rust-i18n/compare/v0.1.0...v0.2.0) (2026-12-02)


### Features

* load a locale's namespaces from one index.json ([c8632db](https://github.com/WentTheFox/laravel-rust-i18n/commit/c8632dbb0d3c9d33de3af3ffb1c75b88e4601413))


### Bug Fixes

* name the combined file _index.json ([213e464](https://github.com/WentTheFox/laravel-rust-i18n/commit/213e4646d0ac4526fb638a6159b6d3c1a3811821))
