//! Rewrites the translation files of version 0.9 and earlier in the framework's format.
//!
//! Those files were ICU MessageFormat in `lang/<locale>/<namespace>.json` (or `_index.json`), next to whole strings in
//! `lang/<locale>.json`. The framework reads one flat `lang/<locale>.json` per language, with `:name` placeholders and
//! plurals as objects. [`upgrade_directory`] merges the former into the latter:
//!
//! - `lang/en/profile.json`'s `apiKeys.none` becomes the key `profile.apiKeys.none` of `lang/en.json`,
//! - `{name}` becomes `:name`, and `#` in a plural becomes its `:count`,
//! - an ICU plural becomes `{"one": "…", "other": "…"}`, with the text around it repeated in each form,
//! - the messages of a `validation` namespace get the framework's English sentences as keys,
//! - `one|many` strings in `lang/<locale>.json` become plural objects.
//!
//! A message that cannot be rewritten is left as it was and reported.

use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

use crate::convert::{self, Error, Options, Report, Warning};
use crate::icu::{self, Node};
use crate::{plural, validation_messages};

/// Upgrades every locale below `directory`, writing its `<locale>.json`. The files that were merged stay where they are.
pub fn upgrade_directory(directory: &Path, options: &Options) -> Result<Report, Error> {
    let mut report = Report::default();

    for locale in locales(directory, &mut report)? {
        let target = directory.join(format!("{locale}.json"));
        let mut messages = Map::new();

        if target.is_file() {
            for (key, value) in read(&target)? {
                let value = match value {
                    Value::String(text) if convert::is_pipe_plural(&text, options) => {
                        convert::value(&locale, &text, options, &mut |note| {
                            report.warnings.push(Warning::new(
                                format!("{locale}.json"),
                                &key,
                                note,
                            ));
                        })
                    }
                    other => other,
                };
                messages.insert(key, value);
            }
        }

        for (namespace, tree) in namespaces(&directory.join(&locale), options)? {
            let mut flat = Vec::new();
            flatten(&namespace, &tree, &mut flat);

            for (key, value) in flat {
                let mut notes = Vec::new();
                let mut value = self::message(&value, |note| notes.push(note));
                let keys = keys(&key);

                // The framework words its validation messages without choosing a form, so only `other` is of use
                if keys != ["(and :count more error)", "(and :count more errors)"]
                    && key.starts_with("validation.")
                    && let Some(other) = value.get("other").cloned()
                {
                    value = other;
                    notes.retain(|note| !note.starts_with("chooses its form"));
                }

                for note in notes {
                    let file = format!("{locale}/{namespace}.json");
                    report.warnings.push(Warning::new(file, &key, note));
                }

                for key in keys {
                    messages.insert(key, value.clone());
                }
            }
        }

        if messages.is_empty() {
            continue;
        }

        if options.source_locale == locale {
            messages.values_mut().for_each(plural::with_all_categories);
        }

        let text =
            serde_json::to_string_pretty(&Value::Object(messages)).unwrap_or_default() + "\n";
        fs::write(&target, text)?;
        report.written.push(target);
    }

    Ok(report)
}

/// Rewrites one ICU message. `note` receives what a person should look at, and the message then stays as it was.
pub fn message(message: &str, mut note: impl FnMut(String)) -> Value {
    let nodes = match icu::parse(message) {
        Ok(nodes) => nodes,
        Err(reason) => {
            note(reason);
            return Value::String(message.to_owned());
        }
    };
    let plurals: Vec<_> = nodes
        .iter()
        .filter_map(|node| match node {
            Node::Plural { name, forms } => Some((name, forms)),
            _ => None,
        })
        .collect();

    match plurals.as_slice() {
        [] => Value::String(render(&nodes, None, &mut note)),
        [(name, forms)] => {
            let at = nodes
                .iter()
                .position(|node| matches!(node, Node::Plural { .. }))
                .unwrap_or_default();
            let forms: Vec<(String, String)> = forms
                .iter()
                .map(|(selector, body)| {
                    let text = render(&nodes[..at], None, &mut note)
                        + &render(body, Some(name), &mut note)
                        + &render(&nodes[at + 1..], None, &mut note);
                    (selector.clone(), text)
                })
                .collect();

            if name.as_str() != "count" {
                note(format!(
                    "chooses its form by `{name}`, but `lang::choice!` passes `:count`"
                ));
            }

            plural::object(&forms)
        }
        _ => {
            note("has more than one plural, which one plural object cannot say".to_owned());
            Value::String(message.to_owned())
        }
    }
}

fn render(nodes: &[Node], plural: Option<&str>, note: &mut dyn FnMut(String)) -> String {
    let mut output = String::new();
    let mut after_placeholder: Option<String> = None;

    for node in nodes {
        let placeholder = match node {
            Node::Text(text) => {
                if let Some(name) = &after_placeholder
                    && text.starts_with(|next: char| next.is_ascii_alphanumeric() || next == '_')
                {
                    note(format!(
                        "has text right after `{{{name}}}`, which `:{name}` would run into"
                    ));
                }
                output.push_str(text);
                None
            }
            Node::Argument(name) => Some(name.as_str()),
            Node::Number => plural,
            Node::Plural { .. } => {
                note("has a plural inside a plural".to_owned());
                None
            }
        };

        if let Some(name) = placeholder {
            output.push(':');
            output.push_str(name);
        }
        after_placeholder = placeholder.map(str::to_owned);
    }

    output
}

/// The keys a message of the dotted `key` is found under. Validation messages are looked up by their English text.
fn keys(key: &str) -> Vec<String> {
    let Some(rule) = key.strip_prefix("validation.") else {
        return vec![key.to_owned()];
    };

    if rule == "more_errors" {
        return vec![
            "(and :count more error)".to_owned(),
            "(and :count more errors)".to_owned(),
        ];
    }

    if let Some(field) = rule.strip_prefix("attributes.") {
        return vec![field.replace('_', " ")];
    }

    let sentences: Vec<String> = validation_messages::TEMPLATES
        .iter()
        .filter(|(_, rules)| rules.contains(&rule))
        .map(|(sentence, _)| (*sentence).to_owned())
        .collect();

    if sentences.is_empty() {
        vec![key.to_owned()]
    } else {
        sentences
    }
}

/// Every locale with a directory of JSON files or a `<locale>.json`.
fn locales(directory: &Path, report: &mut Report) -> Result<Vec<String>, Error> {
    let mut locales = Vec::new();

    for path in fs::read_dir(directory)?.flatten().map(|entry| entry.path()) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };

        let locale = if path.is_dir() {
            name
        } else if let Some(stem) = name.strip_suffix(".json") {
            stem
        } else {
            continue;
        };

        if is_locale(locale) {
            locales.push(locale.to_owned());
        } else if !path.is_dir() {
            report.warnings.push(Warning::new(
                name.to_owned(),
                "",
                "is not a language, and the framework reads every `lang/*.json` as one: move it"
                    .to_owned(),
            ));
        }
    }

    locales.sort();
    locales.dedup();
    Ok(locales)
}

/// Whether a name starts with a language code, as `pt_BR` does and `config` and `vendor` do not.
fn is_locale(name: &str) -> bool {
    let language = name.split(['-', '_']).next().unwrap_or_default();

    matches!(language.len(), 2 | 3) && language.chars().all(|letter| letter.is_ascii_lowercase())
}

/// The namespaces of a locale's directory. A namespace's own file wins over its part of `_index.json`.
fn namespaces(directory: &Path, options: &Options) -> Result<Vec<(String, Value)>, Error> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Ok(Vec::new());
    };
    let mut paths: Vec<_> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    // `_` sorts before the letters, so `_index.json` comes first and is overridden
    paths.sort();
    let mut namespaces = Vec::new();

    for path in paths {
        let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let tree = read(&path)?;

        if stem == "_index" {
            namespaces.extend(tree);
        } else {
            namespaces.push((stem.to_owned(), Value::Object(tree)));
        }
    }

    namespaces.retain(|(namespace, _)| !options.skip.contains(namespace));
    Ok(namespaces)
}

fn flatten(path: &str, node: &Value, flat: &mut Vec<(String, String)>) {
    match node {
        Value::String(message) => flat.push((path.to_owned(), message.clone())),
        Value::Object(children) => {
            for (key, child) in children {
                flatten(&format!("{path}.{key}"), child, flat);
            }
        }
        _ => {}
    }
}

fn read(path: &Path) -> Result<Map<String, Value>, Error> {
    serde_json::from_str(&fs::read_to_string(path)?).map_err(|error| Error::Parse {
        file: path.display().to_string(),
        message: error.to_string(),
    })
}
