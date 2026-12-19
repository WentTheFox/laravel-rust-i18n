//! The integration with a Laravel for Rust application.
//!
//! [`I18nServiceProvider`] registers the [`I18n`] config section, translated validation messages and, with the `minijinja`
//! feature, the template functions. The request's locale is set with [`set_locale`] (or the [`SetLocale`] middleware) and read
//! by [`__`], [`trans`] and [`trans_choice`]. It lives in the request's context, so a queued job starts in the locale of the
//! code that dispatched it.
//!
//! ```no_run
//! # let builder = laravel::Application::configure();
//! builder
//!     .with_providers(|providers| {
//!         providers.add(laravel_rust_i18n::laravel::I18nServiceProvider::new());
//!     })
//!     .with_middleware(|middleware, _| {
//!         middleware.web(|web| {
//!             web.append(laravel_rust_i18n::laravel::SetLocale);
//!         });
//!     });
//! ```

mod routing;
#[cfg(feature = "minijinja")]
mod template;
mod validation;
mod validation_messages;

use std::fmt;
use std::sync::{Arc, OnceLock};

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::context;
use laravel::foundation::ServiceProvider;
use laravel::http::{Middleware, Next, Request, Response};

pub use routing::{LocaleRouting, LocaleUrl, LocalizedRoutes, url_locale};

use crate::{Args, DEFAULT_LOCALE, Translator};

const LOCALE: &str = "laravel_rust_i18n.locale";

type PackageFiles = &'static [(&'static str, &'static str, &'static str)];

/// The localization settings, registered by [`I18nServiceProvider`].
#[derive(Debug, Clone)]
pub struct I18n {
    /// The locale of anything that has not set one: `APP_LOCALE`, or English.
    pub locale: String,
    /// The locale that fills in for missing translations: `APP_FALLBACK_LOCALE`, or English.
    pub fallback: String,
    packages: Vec<(&'static str, PackageFiles)>,
    php_files: bool,
    routing: Option<LocaleRouting>,
    loaded: Arc<OnceLock<&'static Translator>>,
}

impl I18n {
    fn translator(&self, config: &Config) -> &'static Translator {
        self.loaded.get_or_init(|| {
            let translator = Translator::load(config.app.base_path.join("lang"))
                .with_default_locale(self.fallback.clone());
            let translator = if self.php_files {
                translator.with_php_files()
            } else {
                translator
            };
            let translator = self
                .packages
                .iter()
                .fold(translator, |translator, (name, files)| {
                    translator.with_package(name, files.iter().copied())
                });

            // Catalogs live as long as the application, which is as long as the process
            Box::leak(Box::new(translator))
        })
    }
}

/// Registers everything this crate adds to an application.
#[derive(Debug, Clone, Default)]
pub struct I18nServiceProvider {
    packages: Vec<(&'static str, PackageFiles)>,
    php_files: bool,
    routing: Option<LocaleRouting>,
}

impl I18nServiceProvider {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Also reads Laravel's PHP language files. See [`Translator::with_php_files`].
    #[must_use]
    pub fn with_php_files(mut self) -> Self {
        self.php_files = true;
        self
    }

    /// Adds the translations a package ships, as `(locale, namespace, json)`. See [`Translator::with_package`].
    #[must_use]
    pub fn with_package(mut self, name: &'static str, files: PackageFiles) -> Self {
        self.packages.push((name, files));
        self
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
    fn config(&self, config: &mut Config, env: &Env) {
        let setting = |key| {
            env.get::<String>(key)
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| DEFAULT_LOCALE.to_owned())
        };

        config.set(I18n {
            locale: setting("APP_LOCALE"),
            fallback: setting("APP_FALLBACK_LOCALE"),
            packages: self.packages.clone(),
            php_files: self.php_files,
            routing: self.routing,
            loaded: Arc::default(),
        });
    }

    fn register(&self, app: &mut Registrar) {
        validation::register(app.errors());

        #[cfg(feature = "minijinja")]
        template::register(app);
    }
}

static TRANSLATOR: OnceLock<Translator> = OnceLock::new();

/// The application's translator, loaded once from `<base path>/lang` on first use. Catalogs are cached for the life of
/// the process, so a changed translation file needs a restart.
pub fn translator() -> &'static Translator {
    let config = laravel::config();

    match config.get::<I18n>() {
        Some(i18n) => i18n.translator(&config),
        None => TRANSLATOR.get_or_init(|| Translator::load(config.app.base_path.join("lang"))),
    }
}

/// The locale of the current request, command or job: what [`set_locale`] set, otherwise `APP_LOCALE`.
pub fn locale() -> String {
    context::get_hidden(LOCALE).unwrap_or_else(|| {
        laravel::config()
            .get::<I18n>()
            .map_or_else(|| DEFAULT_LOCALE.to_owned(), |i18n| i18n.locale.clone())
    })
}

/// The URL localization configuration registered by [`I18nServiceProvider`].
#[must_use]
pub fn locale_routing() -> Option<LocaleRouting> {
    laravel::config()
        .get::<I18n>()
        .and_then(|i18n| i18n.routing)
}

/// Sets the locale for the rest of the current request, command or job, and for the jobs it dispatches.
pub fn set_locale(locale: impl Into<String>) {
    context::add_hidden(LOCALE, locale.into());
}

/// Translates a key in the current [`locale`]: a dotted path, or a whole string from `lang/<locale>.json`.
pub fn __(key: &str, args: Args) -> String {
    translator().trans(&locale(), key, args)
}

/// The same as [`__`].
pub fn trans(key: &str, args: Args) -> String {
    __(key, args)
}

/// Translates a message whose ICU plural depends on `count`, in the current [`locale`].
pub fn trans_choice(key: &str, count: impl fmt::Display, args: Args) -> String {
    translator().trans_choice(&locale(), key, count, args)
}

/// The messages of the given namespaces in the current [`locale`], for sharing with the frontend. See [`Translator::namespaces`].
pub fn namespaces(names: &[&str]) -> serde_json::Value {
    translator().namespaces(&locale(), names)
}

/// Sets the request's locale to the best match for its `Accept-Language` header. A request without the header keeps
/// `APP_LOCALE`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SetLocale;

impl Middleware for SetLocale {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if let Some(header) = request.header("accept-language") {
            set_locale(translator().resolve_locale(Some(header)));
        }

        Ok(next.run(request).await)
    }
}
