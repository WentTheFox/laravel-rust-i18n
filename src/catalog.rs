use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

/// Shares every message, when given to [`Catalogs::share`] as a namespace.
pub const EVERYTHING: &str = "*";

/// The BCP 47 language tag of a locale as its file spells it: `pt_BR` becomes `pt-BR`.
#[must_use]
pub fn language_tag(locale: &str) -> String {
    locale.replace('_', "-")
}

/// The translations in a `lang` directory, one `<locale>.json` per language, as the framework reads them.
///
/// A value is a string or an object of plural forms. An empty string, or a plural whose `other` form is empty, is not
/// translated yet and is filled in from the fallback locale.
#[derive(Debug, Clone, Default)]
pub struct Catalogs {
    /// Each locale's file name and messages, by its normalized name
    locales: HashMap<String, (String, Map<String, Value>)>,
}

impl Catalogs {
    /// Reads every `<locale>.json` in `directory`. A missing directory or a broken file is logged and skipped.
    pub fn load(directory: impl AsRef<Path>) -> Self {
        let mut catalogs = Self::default();
        let Ok(entries) = fs::read_dir(directory.as_ref()) else {
            tracing::warn!(directory = %directory.as_ref().display(), "no translations to read");
            return catalogs;
        };

        for path in entries.flatten().map(|entry| entry.path()) {
            let Some(locale) = path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_suffix(".json"))
                .filter(|locale| !locale.is_empty() && !locale.starts_with('.'))
            else {
                continue;
            };

            match fs::read_to_string(&path).map(|text| serde_json::from_str::<Map<_, _>>(&text)) {
                Ok(Ok(messages)) => {
                    let messages = messages.into_iter().filter_map(translated).collect();
                    catalogs
                        .locales
                        .insert(normalize(locale), (locale.to_owned(), messages));
                }
                Ok(Err(error)) => {
                    tracing::warn!(path = %path.display(), %error, "not a translation file");
                }
                Err(error) => tracing::warn!(path = %path.display(), %error, "could not be read"),
            }
        }

        catalogs
    }

    /// The message of `key` in `locale`, without its placeholders filled in. A plural gives its `other` form. Like the
    /// framework, it looks in the locale, then the locales it belongs to (`pt_BR`, then `pt`), then those of `fallback`.
    #[must_use]
    pub fn get(&self, locale: &str, fallback: &str, key: &str) -> Option<&str> {
        let value = self
            .chain(locale, fallback)
            .find_map(|(_, messages)| messages.get(key))?;

        match value {
            Value::Object(forms) => forms.get("other").and_then(Value::as_str),
            other => other.as_str(),
        }
    }

    /// The messages whose keys start with one of `namespaces` and a dot, for the frontend: `share("de", "en", &["nav"])`
    /// gives every `nav.…` key. [`EVERYTHING`] shares all messages.
    ///
    /// A plural filled in from another locale than the one asked for gets a `locale` entry, so that the frontend picks its
    /// form by that language's rules.
    #[must_use]
    pub fn share(&self, locale: &str, fallback: &str, namespaces: &[&str]) -> Value {
        let wanted = |key: &str| {
            namespaces.iter().any(|namespace| {
                *namespace == EVERYTHING
                    // Not a sentence that happens to start with the namespace, such as `Saved.`
                    || key
                        .strip_prefix(namespace)
                        .and_then(|rest| rest.strip_prefix('.'))
                        .is_some_and(|rest| !rest.is_empty() && !rest.starts_with(' '))
            })
        };
        let mut shared = Map::new();

        for (name, messages) in self.chain(locale, fallback) {
            for (key, value) in messages {
                if wanted(key) && !shared.contains_key(key) {
                    let mut value = value.clone();

                    if let Value::Object(forms) = &mut value
                        && normalize(name) != normalize(locale)
                    {
                        forms.insert("locale".to_owned(), Value::String(language_tag(name)));
                    }

                    shared.insert(key.clone(), value);
                }
            }
        }

        Value::Object(shared)
    }

    fn chain<'a>(
        &'a self,
        locale: &str,
        fallback: &str,
    ) -> impl Iterator<Item = (&'a str, &'a Map<String, Value>)> {
        let locale = normalize(locale);
        let fallback = normalize(fallback);

        broader(&locale)
            .chain(broader(&fallback))
            .filter_map(|locale| self.locales.get(locale))
            .map(|(name, messages)| (name.as_str(), messages))
            .collect::<Vec<_>>()
            .into_iter()
    }
}

/// The message without what is not translated yet, or nothing when none of it is.
fn translated((key, value): (String, Value)) -> Option<(String, Value)> {
    match value {
        Value::String(text) => (!text.is_empty()).then_some((key, Value::String(text))),
        Value::Object(mut forms) => {
            forms.retain(|_, text| text.as_str().is_some_and(|text| !text.is_empty()));
            forms
                .contains_key("other")
                .then_some((key, Value::Object(forms)))
        }
        _ => None,
    }
}

/// The locale, and then without each of its last parts: `zh_hant_tw`, `zh_hant`, and `zh`.
fn broader(locale: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(locale), |locale| {
        locale.rfind('_').map(|end| &locale[..end])
    })
}

fn normalize(locale: &str) -> String {
    locale.replace('-', "_").to_lowercase()
}
