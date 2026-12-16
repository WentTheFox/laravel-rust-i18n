//! ICU MessageFormat localization for Laravel for Rust applications.
//!
//! Messages live in nested JSON files, `lang/<locale>/<namespace>.json` (or a locale's namespaces together in
//! `lang/<locale>/_index.json`), and are written in ICU MessageFormat, so plurals
//! follow the CLDR rules of each language instead of a `one|many` convention:
//!
//! ```
//! use laravel_rust_i18n::format;
//!
//! let message = "{count, plural, =0 {No files} one {# file} other {# files}}";
//!
//! assert_eq!(format("en", message, &[("count", "1")]), "1 file");
//! assert_eq!(format("en", message, &[("count", "0")]), "No files");
//! ```
//!
//! [`Translator`] loads the catalogs, picks a locale from an `Accept-Language` header and translates keys. Rich text
//! (`<link>…</link>`) and number or date formatting are left to the frontend, which receives whole namespaces from
//! [`Translator::namespaces`]; the `@went.tf/laravel-rust-i18n` npm package formats them there.
//!
//! Supported ICU syntax: `{name}`, `{n, plural, =N zero one two few many other}`, `#`, and `'` quoting. A message that
//! uses anything else is returned as written, so a bad translation shows up as visible text instead of an error.

pub mod convert;

mod catalog;
mod message;

#[cfg(feature = "laravel")]
pub mod laravel;

pub use catalog::{DEFAULT_LOCALE, STRINGS, Translator};
pub use message::{Args, format};
