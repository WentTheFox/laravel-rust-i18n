//! A bridge between `lang/<locale>.json` and Crowdin.
//!
//! Crowdin reads a plural object of a JSON file as unrelated strings, one per category. It does understand the plurals of
//! Android string resources: translators get one string, with the forms their language uses. [`split`] therefore writes
//! each language as two files for Crowdin,
//!
//! - `<locale>.json`, the plain messages,
//! - `<locale>.xml`, the plurals, as Android `<plurals>` named by their keys,
//!
//! and [`merge`] turns what Crowdin sends back into `lang/<locale>.json` again.

use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

use crate::convert::{Error, Options, Report, Warning};
use crate::{plural, upgrade};

/// Writes `<directory>/<locale>.json` and `<directory>/<locale>.xml` for every `<lang>/<locale>.json`. A message is a
/// plural when the source language (`--source-locale`) has it as one.
pub fn split(lang: &Path, directory: &Path, options: &Options) -> Result<Report, Error> {
    let mut report = Report::default();
    let source_locale = &options.source_locale;
    let source = read(&lang.join(format!("{source_locale}.json")))?;
    fs::create_dir_all(directory)?;

    for locale in locales(lang, "json")? {
        let is_source = locale == *source_locale;
        let mut strings = Map::new();
        let mut plurals = Vec::new();

        for (key, value) in read(&lang.join(format!("{locale}.json")))? {
            let mut warn = |message: String| {
                let file = format!("{locale}.json");
                report.warnings.push(Warning::new(file, &key, message));
            };

            if !source.get(&key).is_some_and(Value::is_object) {
                if value.is_object() {
                    warn("is a plural here and not in the source language".to_owned());
                } else {
                    strings.insert(key, value);
                }
                continue;
            }

            let forms = match value {
                Value::Object(forms) => forms,
                other => Map::from_iter([("other".to_owned(), other)]),
            };
            let other = forms.get("other").and_then(Value::as_str);
            let mut kept = Vec::new();

            for (form, text) in &forms {
                let Some(text) = text.as_str() else {
                    continue;
                };

                if !plural::CATEGORIES.contains(&form.as_str()) {
                    warn(format!("has a `{form}` form, which Crowdin cannot hold"));
                } else if !is_source || form == "one" || form == "other" {
                    kept.push((form.clone(), text.to_owned()));
                } else if Some(text) != other {
                    // English only ever picks `one` or `other`
                    warn(format!("has a `{form}` form, which English does not use"));
                }
            }

            if !kept.is_empty() {
                plurals.push((key, kept));
            }
        }

        write_json(
            &directory.join(format!("{locale}.json")),
            strings,
            &mut report,
        )?;

        if source.values().any(Value::is_object) {
            let path = directory.join(format!("{locale}.xml"));
            fs::write(&path, to_xml(&plurals))?;
            report.written.push(path);
        }
    }

    Ok(report)
}

/// Writes `<lang>/<locale>.json` from the `<locale>.json` and `<locale>.xml` of every translation in `directory`, in the
/// source language's key order. The source file itself is left alone.
///
/// Crowdin fills what is not translated with the source text. A plural with no form of its own is left out, so that the
/// fallback language words it.
pub fn merge(directory: &Path, lang: &Path, options: &Options) -> Result<Report, Error> {
    let mut report = Report::default();
    let source_locale = &options.source_locale;
    let source = read(&lang.join(format!("{source_locale}.json")))?;
    let has_plurals = source.values().any(Value::is_object);

    for locale in locales(directory, "json")? {
        if locale == *source_locale {
            continue;
        }

        let mut strings = read(&directory.join(format!("{locale}.json")))?;
        // Without the plurals file, writing the language would drop its plurals
        let mut plurals = if has_plurals {
            read_xml(&directory.join(format!("{locale}.xml")))?
        } else {
            Map::new()
        };
        let mut messages = Map::new();

        for (key, english) in &source {
            let Value::Object(english) = english else {
                if let Some(value) = strings.shift_remove(key) {
                    messages.insert(key.clone(), value);
                }
                continue;
            };
            let Some(Value::Object(forms)) = plurals.shift_remove(key) else {
                continue;
            };
            let translated = forms
                .iter()
                .any(|(form, text)| Some(text) != english.get(form).or(english.get("other")));

            if translated {
                messages.insert(key.clone(), Value::Object(forms));
            }
        }

        write_json(&lang.join(format!("{locale}.json")), messages, &mut report)?;
    }

    Ok(report)
}

fn write_json(path: &Path, messages: Map<String, Value>, report: &mut Report) -> Result<(), Error> {
    let text = serde_json::to_string_pretty(&Value::Object(messages)).unwrap_or_default() + "\n";
    fs::write(path, text)?;
    report.written.push(path.to_owned());
    Ok(())
}

fn read(path: &Path) -> Result<Map<String, Value>, Error> {
    let parse = |message: String| Error::Parse {
        file: path.display().to_string(),
        message,
    };
    let text = fs::read_to_string(path).map_err(|error| parse(error.to_string()))?;

    serde_json::from_str(&text).map_err(|error| parse(error.to_string()))
}

/// The languages that have a `<locale>.<extension>` in `directory`.
fn locales(directory: &Path, extension: &str) -> Result<Vec<String>, Error> {
    let mut locales: Vec<String> = fs::read_dir(directory)?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let locale = name.strip_suffix(extension)?.strip_suffix('.')?;

            upgrade::is_locale(locale).then(|| locale.to_owned())
        })
        .collect();
    locales.sort();
    Ok(locales)
}

fn to_xml(plurals: &[(String, Vec<(String, String)>)]) -> String {
    let mut xml = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n".to_owned();

    for (key, forms) in plurals {
        xml += &format!(
            "    <plurals name=\"{}\">\n",
            entities(key).replace('"', "&quot;")
        );

        for (form, text) in forms {
            let text = entities(&escape(text));
            xml += &format!("        <item quantity=\"{form}\">{text}</item>\n");
        }

        xml += "    </plurals>\n";
    }

    xml + "</resources>\n"
}

fn read_xml(path: &Path) -> Result<Map<String, Value>, Error> {
    let parse = |message: String| Error::Parse {
        file: path.display().to_string(),
        message,
    };
    let text = fs::read_to_string(path).map_err(|error| parse(error.to_string()))?;
    let document = roxmltree::Document::parse(&text).map_err(|error| parse(error.to_string()))?;
    let mut plurals = Map::new();

    for element in document.root_element().children() {
        let Some(key) = element
            .attribute("name")
            .filter(|_| element.has_tag_name("plurals"))
        else {
            continue;
        };
        let forms: Vec<(String, String)> = element
            .children()
            .filter_map(|item| {
                let form = item.attribute("quantity")?;

                Some((form.to_owned(), unescape(&content(item))))
            })
            .collect();
        plurals.insert(key.to_owned(), plural::object(&forms));
    }

    Ok(plurals)
}

/// What is inside an element, with any markup a translator typed written out again.
fn content(node: roxmltree::Node) -> String {
    let mut output = String::new();

    for child in node.children() {
        if child.is_text() {
            output += child.text().unwrap_or_default();
        } else if child.is_element() {
            let name = child.tag_name().name();
            output += &format!("<{name}");

            for attribute in child.attributes() {
                output += &format!(" {}=\"{}\"", attribute.name(), attribute.value());
            }

            output += &format!(">{}</{name}>", content(child));
        }
    }

    output
}

fn entities(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Escapes a message as an Android string resource.
fn escape(text: &str) -> String {
    let mut output = String::new();

    for (at, character) in text.chars().enumerate() {
        match character {
            '\\' | '\'' | '"' => output.extend(['\\', character]),
            '\n' => output += "\\n",
            '\t' => output += "\\t",
            '@' | '?' if at == 0 => output.extend(['\\', character]),
            _ => output.push(character),
        }
    }

    // Android drops the spaces around an unquoted string
    if text.starts_with(' ') || text.ends_with(' ') {
        format!("\"{output}\"")
    } else {
        output
    }
}

fn unescape(text: &str) -> String {
    let text = text
        .strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .filter(|inner| !inner.ends_with('\\'))
        .unwrap_or(text);
    let mut output = String::new();
    let mut characters = text.chars();

    while let Some(character) = characters.next() {
        if character != '\\' {
            output.push(character);
            continue;
        }

        match characters.next() {
            Some('n') => output.push('\n'),
            Some('t') => output.push('\t'),
            Some('u') => {
                let digits: String = characters.by_ref().take(4).collect();

                match u32::from_str_radix(&digits, 16)
                    .ok()
                    .and_then(char::from_u32)
                {
                    Some(decoded) => output.push(decoded),
                    None => output.extend(["\\u", &digits]),
                }
            }
            Some(escaped) => output.push(escaped),
            None => output.push('\\'),
        }
    }

    output
}
