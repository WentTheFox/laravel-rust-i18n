use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

use crate::message::{self, Args};

pub const DEFAULT_LOCALE: &str = "en";

/// Translation catalogs loaded from `<directory>/<locale>/<namespace>.json`.
///
/// A key is `namespace.path.to.message`, so `profile.apiKeys.none` is the nested `apiKeys.none` entry of `profile.json`.
/// Locales fall back to the default locale (English unless changed) for every message they lack.
#[derive(Debug, Clone)]
pub struct Translator {
    catalogs: HashMap<String, Value>,
    default_locale: String,
}

impl Translator {
    /// Reads every `<locale>/*.json` file below `directory`. A missing directory or an unreadable file is logged and
    /// skipped, so a broken translation never takes the application down.
    pub fn load(directory: impl AsRef<Path>) -> Self {
        Self {
            catalogs: load(directory.as_ref()),
            default_locale: DEFAULT_LOCALE.to_owned(),
        }
    }

    #[must_use]
    pub fn with_default_locale(mut self, locale: impl Into<String>) -> Self {
        self.default_locale = locale.into();
        self
    }

    pub fn default_locale(&self) -> &str {
        &self.default_locale
    }

    /// The locale codes that have at least one catalog, in no particular order.
    pub fn locales(&self) -> impl Iterator<Item = &str> {
        self.catalogs.keys().map(String::as_str)
    }

    /// The BCP 47 language tag of a locale as this catalog spells it: `pt_BR` becomes `pt-BR`. The same conversion the
    /// npm package's `languageTag` does, for `<html lang>` and other places that want a tag.
    pub fn language_tag(locale: &str) -> String {
        locale.replace('_', "-")
    }

    /// Picks the best available locale for an `Accept-Language` header, honouring `q` weights and ignoring case, and
    /// falling back to the default locale. `pt-BR` finds `pt_BR` first and `pt` second.
    pub fn resolve_locale(&self, accept_language: Option<&str>) -> &str {
        let mut candidates: Vec<(f32, &str)> = accept_language
            .unwrap_or_default()
            .split(',')
            .filter_map(|entry| {
                let mut parts = entry.split(';');
                let tag = parts.next()?.trim();
                let quality = parts
                    .find_map(|parameter| parameter.trim().strip_prefix("q=")?.parse().ok())
                    .unwrap_or(1.0);

                (quality > 0.0 && !tag.is_empty()).then_some((quality, tag))
            })
            .collect();

        candidates.sort_by(|a, b| b.0.total_cmp(&a.0));

        candidates
            .iter()
            .find_map(|(_, tag)| {
                let language = tag.split('-').next()?;

                [tag.replace('-', "_").as_str(), language]
                    .into_iter()
                    .find_map(|code| self.find_locale(code))
            })
            .unwrap_or(&self.default_locale)
    }

    /// Translates a dotted key such as `timestampPicker.picker.label.date`, returning the key itself when no catalog has it.
    pub fn trans(&self, locale: &str, key: &str, args: Args) -> String {
        match self
            .lookup(locale, key)
            .or_else(|| self.lookup(&self.default_locale, key))
        {
            Some(Value::String(message)) => message::format(locale, message, args),
            _ => key.to_owned(),
        }
    }

    /// Returns whole namespaces (one per `<locale>/<namespace>.json` file, or the top-level keys of `<locale>/_index.json`) with the
    /// default locale filling any gaps,
    /// ready to share with a frontend that formats the messages itself.
    pub fn namespaces(&self, locale: &str, names: &[&str]) -> Value {
        names
            .iter()
            .filter_map(|name| {
                let mut merged = self.lookup(&self.default_locale, name)?.clone();

                if locale != self.default_locale
                    && let Some(localized) = self.lookup(locale, name)
                {
                    merge(&mut merged, localized);
                }

                Some(((*name).to_owned(), merged))
            })
            .collect::<Map<_, _>>()
            .into()
    }

    fn find_locale(&self, code: &str) -> Option<&str> {
        self.catalogs
            .keys()
            .find(|locale| locale.eq_ignore_ascii_case(code))
            .map(String::as_str)
    }

    fn lookup(&self, locale: &str, key: &str) -> Option<&Value> {
        key.split('.')
            .try_fold(self.catalogs.get(locale)?, |node, segment| {
                node.get(segment)
            })
    }
}

fn merge(base: &mut Value, overlay: &Value) {
    match (base, overlay) {
        (Value::Object(base), Value::Object(overlay)) => {
            for (key, value) in overlay {
                match base.get_mut(key) {
                    Some(existing) => merge(existing, value),
                    None => {
                        base.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        (base, overlay) => *base = overlay.clone(),
    }
}

fn load(directory: &Path) -> HashMap<String, Value> {
    let Ok(entries) = fs::read_dir(directory) else {
        tracing::warn!(directory = %directory.display(), "translations directory is missing");
        return HashMap::new();
    };

    entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let locale = entry.file_name().into_string().ok()?;
            let namespaces = load_locale(&entry.path());

            (!namespaces.is_empty()).then(|| (locale, Value::Object(namespaces)))
        })
        .collect()
}

/// The file name (without `.json`) whose top-level keys are namespaces, so a locale can keep all its messages in one file.
/// The underscore keeps it from clashing with a namespace that happens to be called `index`.
pub const COMBINED_FILE: &str = "_index";

fn load_locale(directory: &Path) -> Map<String, Value> {
    let mut combined = Map::new();
    let mut separate = Map::new();

    for file in fs::read_dir(directory).into_iter().flatten().flatten() {
        let path = file.path();

        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }

        let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let Some(messages) = read_json(&path) else {
            continue;
        };

        if stem != COMBINED_FILE {
            separate.insert(stem.to_owned(), messages);
        } else if let Value::Object(namespaces) = messages {
            combined.extend(namespaces);
        } else {
            tracing::error!(path = %path.display(), "a combined translation file must be a JSON object of namespaces");
        }
    }

    // A namespace that also has a file of its own is taken from that file
    combined.extend(separate);
    combined
}

fn read_json(path: &Path) -> Option<Value> {
    match fs::read_to_string(path).map(|contents| serde_json::from_str(&contents)) {
        Ok(Ok(messages)) => Some(messages),
        Ok(Err(error)) => {
            tracing::error!(path = %path.display(), %error, "invalid translation file");
            None
        }
        Err(error) => {
            tracing::error!(path = %path.display(), %error, "unreadable translation file");
            None
        }
    }
}
