use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::convert;
use crate::message::{self, Args};

pub const DEFAULT_LOCALE: &str = "en";

/// The namespace that holds the messages of `<directory>/<locale>.json`, whose keys are whole strings such as
/// `"Welcome back, {name}!"` rather than dotted paths. Pass it to [`Translator::namespaces`] to share them.
pub const STRINGS: &str = "*";

/// Translation catalogs loaded from `<directory>/<locale>/<namespace>.json`.
///
/// A key is `namespace.path.to.message`, so `profile.apiKeys.none` is the nested `apiKeys.none` entry of `profile.json`.
/// Locales fall back to the default locale (English unless changed) for every message they lack.
#[derive(Debug, Clone)]
pub struct Translator {
    catalogs: HashMap<String, Value>,
    default_locale: String,
    directory: PathBuf,
}

impl Translator {
    /// Reads the translations below `directory`: every `<locale>/*.json` file as a namespace, and `<locale>.json` as that
    /// locale's [`STRINGS`]. In a `<locale>.json` from a Laravel app, `:name` placeholders are read as `{name}` and `|` plurals
    /// are left out, because plurals are ICU only.
    ///
    /// A missing directory or an unreadable file is logged and skipped, so a broken translation never takes the application
    /// down.
    pub fn load(directory: impl AsRef<Path>) -> Self {
        Self {
            catalogs: load(directory.as_ref()),
            default_locale: DEFAULT_LOCALE.to_owned(),
            directory: directory.as_ref().to_owned(),
        }
    }

    /// Adds the translations a package ships, as `(locale, namespace, json)`, usually from `include_str!`. Its keys carry the
    /// package's name: `billing::invoice.paid`. The application overrides any of them in
    /// `<directory>/vendor/<package>/<locale>/<namespace>.json`.
    #[must_use]
    pub fn with_package<'a>(
        mut self,
        package: &str,
        files: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>,
    ) -> Self {
        for (locale, namespace, json) in files {
            let mut messages: Value = match serde_json::from_str(json) {
                Ok(messages) => messages,
                Err(error) => {
                    tracing::error!(package, locale, namespace, %error, "invalid package translations");
                    continue;
                }
            };

            let overrides = self
                .directory
                .join("vendor")
                .join(package)
                .join(locale)
                .join(format!("{namespace}.json"));
            if overrides.exists()
                && let Some(overrides) = read_json(&overrides)
            {
                merge(&mut messages, &overrides);
            }

            let catalog = self
                .catalogs
                .entry(locale.to_owned())
                .or_insert_with(|| Value::Object(Map::new()));
            if let Value::Object(namespaces) = catalog {
                namespaces.insert(format!("{package}::{namespace}"), messages);
            }
        }

        self
    }

    /// Also reads Laravel's `<locale>/*.php` files, for the namespaces that no JSON file has. `:name` placeholders are read as
    /// `{name}`; `|` plurals are logged and left out until the file is converted, because plurals are ICU only.
    #[must_use]
    pub fn with_php_files(mut self) -> Self {
        for entry in fs::read_dir(&self.directory)
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = entry.path();
            let Some(locale) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !path.is_dir() || locale == "vendor" {
                continue;
            }

            let mut found = Map::new();
            for file in fs::read_dir(&path).into_iter().flatten().flatten() {
                let file = file.path();
                if file.extension().is_some_and(|extension| extension == "php")
                    && let Some(stem) = file.file_stem().and_then(|stem| stem.to_str())
                    && let Some(messages) = read_php(locale, &file)
                {
                    found.insert(stem.to_owned(), messages);
                }
            }
            if found.is_empty() {
                continue;
            }

            let catalog = self
                .catalogs
                .entry(locale.to_owned())
                .or_insert_with(|| Value::Object(Map::new()));
            if let Value::Object(namespaces) = catalog {
                for (namespace, messages) in found {
                    namespaces.entry(namespace).or_insert(messages);
                }
            }
        }

        self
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

    /// Translates a key, which is either a dotted path such as `timestampPicker.picker.label.date` or a whole string from
    /// `<locale>.json`. A key without a translation is formatted as the message itself, so `"Hello {name}"` works before
    /// anybody has translated it.
    pub fn trans(&self, locale: &str, key: &str, args: Args) -> String {
        message::format(locale, self.message(locale, key).unwrap_or(key), args)
    }

    /// Translates a message whose plural depends on `count`, which the message receives as `{count}`:
    /// `{count, plural, one {# file} other {# files}}`.
    ///
    /// This is [`trans`](Self::trans) with one argument filled in. Plurals are ICU MessageFormat; Laravel's `one|many` syntax is
    /// not supported.
    pub fn trans_choice(
        &self,
        locale: &str,
        key: &str,
        count: impl std::fmt::Display,
        args: Args,
    ) -> String {
        let count = count.to_string();
        let mut all = vec![("count", count.as_str())];
        all.extend_from_slice(args);

        self.trans(locale, key, &all)
    }

    /// The unformatted message of a key in `locale`, or in the default locale when `locale` lacks it.
    pub fn message(&self, locale: &str, key: &str) -> Option<&str> {
        [locale, &self.default_locale]
            .into_iter()
            .find_map(|locale| {
                let strings = self.catalogs.get(locale)?.get(STRINGS);

                strings
                    .and_then(|strings| strings.get(key))
                    .or_else(|| self.lookup(locale, key))?
                    .as_str()
            })
    }

    /// Returns whole namespaces (one per `<locale>/<namespace>.json` file, the top-level keys of `<locale>/_index.json`, or
    /// [`STRINGS`]) with the default locale filling any gaps, ready to share with a frontend that formats the messages itself.
    pub fn namespaces(&self, locale: &str, names: &[&str]) -> Value {
        let get = |locale: &str, name: &str| self.catalogs.get(locale)?.get(name);

        names
            .iter()
            .filter_map(|name| {
                let mut merged = match (get(&self.default_locale, name), get(locale, name)) {
                    (Some(fallback), _) => fallback.clone(),
                    (None, Some(_)) => Value::Object(Map::new()),
                    (None, None) => return None,
                };

                if let Some(localized) = get(locale, name) {
                    merge(&mut merged, localized);
                }

                Some(((*name).to_owned(), merged))
            })
            .collect::<Map<_, _>>()
            .into()
    }

    /// A catalog with namespaces defines its locales; a stray `<locale>.json` beside them does not add one. An application that
    /// translates with whole strings alone has its locales from those.
    fn find_locale(&self, code: &str) -> Option<&str> {
        let has_namespaces = |catalog: &Value| {
            catalog
                .as_object()
                .is_some_and(|namespaces| namespaces.keys().any(|name| name != STRINGS))
        };
        let strings_only = !self.catalogs.values().any(has_namespaces);

        self.catalogs
            .iter()
            .filter(|(_, catalog)| strings_only || has_namespaces(catalog))
            .map(|(locale, _)| locale.as_str())
            .find(|locale| locale.eq_ignore_ascii_case(code))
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

    let mut catalogs: HashMap<String, Map<String, Value>> = HashMap::new();

    for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_dir() {
            let Some(locale) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if locale == "vendor" {
                continue;
            }

            let namespaces = load_locale(&path);
            if !namespaces.is_empty() {
                catalogs
                    .entry(locale.to_owned())
                    .or_default()
                    .extend(namespaces);
            }
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
            && let Some(locale) = path.file_stem().and_then(|stem| stem.to_str())
            && is_locale_name(locale)
        {
            match read_json(&path) {
                Some(Value::Object(strings)) => {
                    catalogs
                        .entry(locale.to_owned())
                        .or_default()
                        .insert(STRINGS.to_owned(), whole_strings(locale, &path, strings));
                }
                Some(_) => {
                    tracing::error!(path = %path.display(), "a locale's translation file must be a JSON object");
                }
                None => {}
            }
        }
    }

    catalogs
        .into_iter()
        .map(|(locale, namespaces)| (locale, Value::Object(namespaces)))
        .collect()
}

/// Whether a file beside the locale directories is named after a locale (`de`, `pt_BR`, `zh-Hans`). A `lang` directory has other
/// JSON in it too, such as a `config.json` or the `php_de.json` that frontend plugins generate.
fn is_locale_name(name: &str) -> bool {
    let mut subtags = name.split(['_', '-']);
    let language = subtags.next().unwrap_or_default();

    matches!(language.len(), 2 | 3)
        && language != "php"
        && language
            .chars()
            .all(|character| character.is_ascii_lowercase())
        && subtags.all(|subtag| {
            !subtag.is_empty()
                && subtag
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric())
        })
}

/// The messages of a `<locale>.json`. An entry whose key has a `:placeholder` comes from a Laravel app and is in its syntax.
fn whole_strings(locale: &str, path: &Path, strings: Map<String, Value>) -> Value {
    let mut messages = Map::new();
    let mut plurals = 0;

    for (key, value) in strings {
        match value {
            Value::String(message) if convert::has_placeholders(&key) => {
                if convert::is_pipe_plural(&message) {
                    plurals += 1;
                    continue;
                }

                let (converted, _) =
                    convert::convert_message(locale, &message, &convert::Options::default());
                messages.insert(key, Value::String(converted));
            }
            other => {
                messages.insert(key, other);
            }
        }
    }

    if plurals > 0 {
        tracing::debug!(
            path = %path.display(),
            plurals,
            "Laravel's `|` plurals are not supported, plurals are ICU only: these messages are left out"
        );
    }

    Value::Object(messages)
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

fn read_php(locale: &str, path: &Path) -> Option<Value> {
    let parsed = fs::read_to_string(path)
        .map_err(|error| error.to_string())
        .and_then(|source| convert::parse_php(&source));

    match parsed {
        Ok(messages) => Some(php_messages(locale, path, "", messages)),
        Err(error) => {
            tracing::error!(path = %path.display(), %error, "unreadable PHP translation file");
            None
        }
    }
}

fn php_messages(locale: &str, path: &Path, key: &str, node: Value) -> Value {
    let Value::Object(children) = node else {
        return node;
    };

    let mut messages = Map::new();

    for (name, child) in children {
        let here = if key.is_empty() {
            name.clone()
        } else {
            format!("{key}.{name}")
        };

        match child {
            Value::String(message) if convert::is_pipe_plural(&message) => {
                tracing::error!(
                    path = %path.display(),
                    key = here,
                    "Laravel's `|` plurals are not supported, plurals are ICU only: run `laravel-rust-i18n convert`"
                );
            }
            Value::String(message) => {
                let (converted, _) =
                    convert::convert_message(locale, &message, &convert::Options::default());
                messages.insert(name, Value::String(converted));
            }
            other => {
                messages.insert(name, php_messages(locale, path, &here, other));
            }
        }
    }

    Value::Object(messages)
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
