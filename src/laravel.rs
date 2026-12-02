use std::sync::OnceLock;

use crate::Translator;

static TRANSLATOR: OnceLock<Translator> = OnceLock::new();

/// The application's translator, loaded once from `<base path>/lang` on first use. Catalogs are cached for the life of
/// the process, so a changed translation file needs a restart.
pub fn translator() -> &'static Translator {
    TRANSLATOR.get_or_init(|| Translator::load(laravel::config().app.base_path.join("lang")))
}
