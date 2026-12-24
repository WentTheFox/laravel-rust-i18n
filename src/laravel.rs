//! The integration with a Laravel for Rust application, next to the framework's `laravel::lang`.
//!
//! [`I18nServiceProvider`] registers the languages [`LocalizedRoutes`] puts in URLs, and [`translations`] shares messages
//! with the frontend. Both use the framework's locale, so `lang::set_locale` and `lang::locale` are all there is to it.
//!
//! ```no_run
//! use laravel_rust_i18n::laravel::{I18nServiceProvider, LocaleRouting, LocalizedRoutes};
//!
//! const LANGUAGES: &[(&str, &str)] = &[("en", "en"), ("de", "de")];
//!
//! # let builder = laravel::Application::configure();
//! builder
//!     .with_providers(|providers| {
//!         providers.add(I18nServiceProvider::new().with_locale_routing(LocaleRouting::new(LANGUAGES)));
//!     })
//!     .with_middleware(|middleware, _| {
//!         middleware.web(|web| {
//!             web.append(LocalizedRoutes);
//!         });
//!     });
//! ```

mod routing;

use std::sync::{Arc, OnceLock};

use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;
use laravel::lang;

pub use routing::{LocaleRouting, LocaleUrl, LocalizedRoutes, url_locale};

use crate::Catalogs;

/// The settings registered by [`I18nServiceProvider`].
#[derive(Debug, Clone, Default)]
pub struct I18n {
    routing: Option<LocaleRouting>,
    catalogs: Arc<OnceLock<&'static Catalogs>>,
}

/// Registers what this crate adds to an application.
#[derive(Debug, Clone, Default)]
pub struct I18nServiceProvider {
    routing: Option<LocaleRouting>,
}

impl I18nServiceProvider {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the languages the application exposes in URLs and how URLs select one.
    /// [`LocalizedRoutes`] applies it.
    #[must_use]
    pub fn with_locale_routing(mut self, routing: LocaleRouting) -> Self {
        self.routing = Some(routing);
        self
    }
}

impl ServiceProvider for I18nServiceProvider {
    fn config(&self, config: &mut Config, _: &Env) {
        config.set(I18n {
            routing: self.routing,
            catalogs: Arc::default(),
        });
    }
}

static CATALOGS: OnceLock<Catalogs> = OnceLock::new();

/// The application's `<base path>/lang` files, read once on first use, so a changed file needs a restart.
pub fn catalogs() -> &'static Catalogs {
    let config = laravel::config();
    let load = || Catalogs::load(config.app.base_path.join("lang"));

    match config.get::<I18n>() {
        // Catalogs live as long as the application, which is as long as the process
        Some(i18n) => i18n.catalogs.get_or_init(|| Box::leak(Box::new(load()))),
        None => CATALOGS.get_or_init(load),
    }
}

/// The messages of the given namespaces in the current language, for sharing with the frontend. See [`Catalogs::share`].
pub fn translations(namespaces: &[&str]) -> serde_json::Value {
    translations_in(&lang::locale(), namespaces)
}

/// The same as [`translations`], in a language of your choosing.
pub fn translations_in(locale: &str, namespaces: &[&str]) -> serde_json::Value {
    catalogs().share(locale, &laravel::config().app.fallback_locale, namespaces)
}

/// The message of `key` in a language other than the current one, without its placeholders filled in, or the key when no
/// file has it. In the current language, use `laravel::lang::get!`.
pub fn get_in(locale: &str, key: &str) -> String {
    catalogs()
        .get(locale, &laravel::config().app.fallback_locale, key)
        .unwrap_or(key)
        .to_owned()
}

/// The URL localization configuration registered by [`I18nServiceProvider`].
#[must_use]
pub fn locale_routing() -> Option<LocaleRouting> {
    laravel::config()
        .get::<I18n>()
        .and_then(|i18n| i18n.routing)
}
