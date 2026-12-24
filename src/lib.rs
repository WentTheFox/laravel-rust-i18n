//! What [Laravel for Rust's localization](https://laravel.com/rust/docs/localization) leaves to the application: localized
//! URLs, sharing translations with a JavaScript frontend, converting older translation files to the framework's format,
//! and [syncing them with Crowdin](crowdin).
//!
//! Translating itself is the framework's job (`laravel::lang::get!` and `laravel::lang::choice!`). This crate reads the same
//! `lang/<locale>.json` files, so the browser gets the same text as the server:
//!
//! ```
//! use laravel_rust_i18n::Catalogs;
//!
//! # fn main() -> std::io::Result<()> {
//! # let directory = std::env::temp_dir().join("laravel-rust-i18n-doc");
//! # std::fs::create_dir_all(&directory)?;
//! # std::fs::write(directory.join("en.json"), r#"{"nav.home": "Home", "nav.back": "Back"}"#)?;
//! let catalogs = Catalogs::load(&directory);
//!
//! assert_eq!(catalogs.share("de", "en", &["nav"])["nav.home"], "Home");
//! # Ok(())
//! # }
//! ```

pub mod convert;
pub mod crowdin;
pub mod upgrade;

mod catalog;
mod icu;
mod plural;
mod validation_messages;

#[cfg(feature = "laravel")]
pub mod laravel;

pub use catalog::{Catalogs, EVERYTHING, language_tag};
