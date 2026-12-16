//! Converts Laravel PHP language files (`lang/<locale>/<file>.php`) to ICU MessageFormat JSON.
//!
//! What it rewrites in each message:
//!
//! - `:name` becomes `{name}` (`:count` becomes `#` inside a plural),
//! - `one|other` and `{0} none|{1} one|[2,*] many` become `{count, plural, …}`,
//! - positional tags `<0>…</0>` and `<0/>` become the named `<t0>…</t0>` the frontend helpers fill,
//! - literal braces and apostrophes are quoted so ICU does not read them as syntax.
//!
//! A conversion that cannot be done faithfully is left as it was and reported as a [`Warning`]: Laravel's `|` plurals
//! only know "one" and "not one", so for a language with more categories (Russian, Arabic, Polish…) the converted
//! `one`/`other` pair is a starting point that a translator has to complete.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use icu_locale::Locale;
use icu_plurals::{PluralCategory, PluralRules};
use serde_json::{Map, Value};

#[derive(Debug, Clone)]
pub struct Options {
    /// The placeholder Laravel fills with the number of a plural message (`trans_choice` adds `:count` itself).
    pub count_name: String,
    /// File stems to leave out, such as `validation` or `passwords`.
    pub skip: Vec<String>,
    /// Replace JSON files that already exist.
    pub overwrite: bool,
    /// Write one `<locale>/_index.json` per locale, with each file's messages under its name, instead of one file each.
    pub single_file: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            count_name: "count".to_owned(),
            skip: Vec::new(),
            overwrite: false,
            single_file: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    /// `locale/file.php` the message came from
    pub file: String,
    /// Dotted path of the message inside the file
    pub key: String,
    pub message: String,
}

impl fmt::Display for Warning {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}: {}", self.file, self.key, self.message)
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub written: Vec<PathBuf>,
    /// Existing JSON files left alone because `overwrite` is off
    pub kept: Vec<PathBuf>,
    pub warnings: Vec<Warning>,
}

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Parse { file: String, message: String },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "{error}"),
            Self::Parse { file, message } => write!(formatter, "{file}: {message}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Converts every `<input>/<locale>/*.php` into `<output>/<locale>/*.json`, or with `single_file` into one
/// `<output>/<locale>/_index.json`.
pub fn convert_directory(input: &Path, output: &Path, options: &Options) -> Result<Report, Error> {
    let mut report = Report::default();
    let mut locales: Vec<_> = fs::read_dir(input)?
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .collect();
    locales.sort_by_key(fs::DirEntry::file_name);

    for locale_entry in locales {
        let locale = locale_entry.file_name().to_string_lossy().into_owned();
        let mut files: Vec<_> = fs::read_dir(locale_entry.path())?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "php"))
            .collect();
        files.sort();
        let mut combined = Map::new();

        for path in files {
            let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };

            if options.skip.iter().any(|skipped| skipped == stem) {
                continue;
            }

            let target = output.join(&locale).join(format!("{stem}.json"));

            if !options.single_file && target.exists() && !options.overwrite {
                report.kept.push(target);
                continue;
            }

            let label = format!("{locale}/{stem}.php");
            let (messages, warnings) =
                convert_file(&locale, &label, &fs::read_to_string(&path)?, options)?;

            if options.single_file {
                combined.insert(stem.to_owned(), messages);
                report.warnings.extend(warnings);
                continue;
            }

            fs::create_dir_all(target.parent().unwrap_or(output))?;
            fs::write(
                &target,
                serde_json::to_string_pretty(&messages).unwrap_or_default() + "\n",
            )?;

            report.written.push(target);
            report.warnings.extend(warnings);
        }

        if options.single_file && !combined.is_empty() {
            let target = output.join(&locale).join("_index.json");

            if target.exists() && !options.overwrite {
                report.kept.push(target);
                continue;
            }

            fs::create_dir_all(target.parent().unwrap_or(output))?;
            fs::write(
                &target,
                serde_json::to_string_pretty(&Value::Object(combined)).unwrap_or_default() + "\n",
            )?;
            report.written.push(target);
        }
    }

    Ok(report)
}

/// Converts the source of one PHP language file. `label` only names the file in warnings and errors.
pub fn convert_file(
    locale: &str,
    label: &str,
    source: &str,
    options: &Options,
) -> Result<(Value, Vec<Warning>), Error> {
    let parsed = parse_php(source).map_err(|message| Error::Parse {
        file: label.to_owned(),
        message,
    })?;
    let mut warnings = Vec::new();
    let converted = convert_tree(locale, label, "", &parsed, options, &mut warnings);

    Ok((converted, warnings))
}

fn convert_tree(
    locale: &str,
    file: &str,
    path: &str,
    node: &Value,
    options: &Options,
    warnings: &mut Vec<Warning>,
) -> Value {
    match node {
        Value::String(message) => {
            let (converted, notes) = convert_message(locale, message, options);

            warnings.extend(notes.into_iter().map(|message| Warning {
                file: file.to_owned(),
                key: path.to_owned(),
                message,
            }));

            Value::String(converted)
        }
        Value::Object(children) => Value::Object(
            children
                .iter()
                .map(|(key, child)| {
                    let child_path = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };

                    (
                        key.clone(),
                        convert_tree(locale, file, &child_path, child, options, warnings),
                    )
                })
                .collect::<Map<_, _>>(),
        ),
        other => other.clone(),
    }
}

/// Converts one Laravel message to ICU MessageFormat, returning it with anything a person should look at.
pub fn convert_message(locale: &str, message: &str, options: &Options) -> (String, Vec<String>) {
    let mut notes = Vec::new();

    // When the plural conversion gives up it leaves a note saying why, and the message is converted as plain text
    let converted = if message.contains('|')
        && let Some(converted) = convert_choice(locale, message, options, &mut notes)
    {
        converted
    } else {
        text(message, false, options, &mut notes)
    };

    if !tags_are_balanced(&converted) {
        notes.push(
            "has tags that do not pair up (a closing tag is probably missing or mistyped), so the frontend shows it as written"
                .to_owned(),
        );
    }

    (converted, notes)
}

/// Whether every `<tN>` has a matching `</tN>`, which the frontend needs to render the message.
fn tags_are_balanced(message: &str) -> bool {
    let mut open: Vec<&str> = Vec::new();
    let mut rest = message;

    while let Some(start) = rest.find('<') {
        rest = &rest[start..];
        let Some(end) = rest.find('>') else {
            return true;
        };
        let tag = &rest[1..end];
        let (closing, name) = tag
            .strip_prefix('/')
            .map_or((false, tag), |name| (true, name));

        if name.len() > 1
            && name.starts_with('t')
            && name[1..].chars().all(|digit| digit.is_ascii_digit())
        {
            if closing {
                if open.pop() != Some(name) {
                    return false;
                }
            } else {
                open.push(name);
            }
        }

        rest = &rest[end + 1..];
    }

    open.is_empty()
}

/// Whether a Laravel message is a `|` plural, by the same test the conversion uses.
pub(crate) fn is_pipe_plural(message: &str) -> bool {
    let options = Options::default();

    message.contains('|')
        && (message.contains(&format!(":{}", options.count_name))
            || message
                .split('|')
                .any(|part| !matches!(parse_form(part), Form::Plain(_))))
}

/// Whether a text has a Laravel `:placeholder` in it.
pub(crate) fn has_placeholders(text: &str) -> bool {
    let characters: Vec<char> = text.chars().collect();

    (0..characters.len()).any(|index| is_placeholder_start(&characters, index))
}

enum Form<'a> {
    Exact(i64, &'a str),
    Range(i64, Option<i64>, &'a str),
    Plain(&'a str),
}

fn parse_form(part: &str) -> Form<'_> {
    let part = part.trim();

    if let Some(rest) = part.strip_prefix('{')
        && let Some((condition, body)) = rest.split_once('}')
        && let Ok(number) = condition.trim().parse()
    {
        return Form::Exact(number, body.trim());
    }

    if let Some(rest) = part.strip_prefix('[')
        && let Some((condition, body)) = rest.split_once(']')
        && let Some((from, to)) = condition.split_once(',')
        && let Ok(from) = from.trim().parse()
    {
        let to = match to.trim() {
            "*" => Some(None),
            to => to.parse().ok().map(Some),
        };

        if let Some(to) = to {
            return Form::Range(from, to, body.trim());
        }
    }

    Form::Plain(part)
}

fn convert_choice(
    locale: &str,
    message: &str,
    options: &Options,
    notes: &mut Vec<String>,
) -> Option<String> {
    let forms: Vec<Form> = message.split('|').map(parse_form).collect();
    let has_conditions = forms.iter().any(|form| !matches!(form, Form::Plain(_)));
    let placeholder = format!(":{}", options.count_name);

    if !has_conditions && !message.contains(&placeholder) {
        notes.push(format!(
            "contains `|` but no `{placeholder}`, so it was kept as text; convert it by hand if it is a plural"
        ));
        return None;
    }

    let plain: Vec<&str> = forms
        .iter()
        .filter_map(|form| match form {
            Form::Plain(body) => Some(*body),
            _ => None,
        })
        .collect();

    // More than two forms are picked by a per-language rule in Laravel, which maps onto the CLDR categories
    let mapped = laravel_categories(locale).filter(|categories| categories.len() == plain.len());

    if plain.len() > 2 && mapped.is_none() {
        notes.push(format!(
            "has {} unconditioned plural forms and no known mapping to the CLDR categories of {locale}; rewrite it by hand",
            plain.len()
        ));
        return None;
    }

    let mut branches: Vec<(String, &str)> = Vec::new();

    for form in &forms {
        match form {
            Form::Exact(number, body) => branches.push((format!("={number}"), body)),
            // `[2,*]` is open-ended, so it is the catch-all
            Form::Range(_, None, body) => branches.push(("other".to_owned(), body)),
            Form::Range(from, Some(to), body) if to >= from && to - from < 4 => {
                branches.extend((*from..=*to).map(|number| (format!("={number}"), *body)));
            }
            Form::Range(from, Some(to), _) => {
                notes.push(format!(
                    "the range [{from},{to}] is too wide to expand into exact matches"
                ));
                return None;
            }
            Form::Plain(_) => {}
        }
    }

    match (plain.as_slice(), mapped) {
        ([only], _) => branches.push(("other".to_owned(), only)),
        ([first, second], None) => {
            branches.push(("one".to_owned(), first));
            branches.push(("other".to_owned(), second));
        }
        (forms, Some(categories)) => {
            branches.extend(
                categories
                    .iter()
                    .zip(forms)
                    .map(|(category, body)| ((*category).to_owned(), *body)),
            );

            // The last form also serves the fractions that CLDR gives `other`, which Laravel has no separate form for
            if let (Some(last), Some(&category)) = (forms.last(), categories.last())
                && category != "other"
            {
                branches.push(("other".to_owned(), last));
            }
        }
        _ => {}
    }

    if !branches.iter().any(|(selector, _)| selector == "other") {
        notes.push("has no catch-all form, which ICU requires".to_owned());
        return None;
    }

    let missing = missing_categories(locale, &branches);

    if !missing.is_empty() {
        notes.push(format!(
            "{locale} also uses the plural categories {}, which Laravel's forms do not cover; a translator should complete them",
            missing.join(", ")
        ));
    }

    let mut converted = format!("{{{}, plural,", options.count_name);

    for (selector, body) in branches {
        converted.push_str(&format!(
            " {selector} {{{}}}",
            text(body, true, options, notes)
        ));
    }

    converted.push('}');
    Some(converted)
}

/// Laravel's plural form index (`MessageSelector::getPluralIndex`) for the languages with three or more forms, as the
/// CLDR category each index corresponds to. Languages with one or two forms need no table: they are `one`/`other`.
fn laravel_categories(locale: &str) -> Option<&'static [&'static str]> {
    let language = locale.split(['_', '-']).next()?;

    Some(match language {
        "ru" | "uk" | "be" | "pl" => &["one", "few", "many"],
        "hr" | "sr" | "bs" | "cs" | "sk" | "lt" | "ro" => &["one", "few", "other"],
        "ga" => &["one", "two", "other"],
        "sl" => &["one", "two", "few", "other"],
        "mt" => &["one", "few", "many", "other"],
        "lv" => &["zero", "one", "other"],
        "ar" => &["zero", "one", "two", "few", "many", "other"],
        _ => return None,
    })
}

/// The CLDR cardinal categories of `locale` that the converted branches do not have. `many` is ignored for the
/// languages where it only means millions (French, Spanish…) or decimals (Czech, Lithuanian…).
fn missing_categories(locale: &str, branches: &[(String, &str)]) -> Vec<&'static str> {
    let Ok(parsed) = Locale::try_from_str(&locale.replace('_', "-")) else {
        return Vec::new();
    };
    let Ok(rules) = PluralRules::try_new_cardinal(parsed.into()) else {
        return Vec::new();
    };
    let language = locale.split(['_', '-']).next().unwrap_or_default();
    let many_is_marginal = matches!(
        language,
        "pt" | "fr" | "es" | "it" | "ca" | "cs" | "sk" | "lt"
    );

    rules
        .categories()
        .filter_map(|category| match category {
            PluralCategory::Zero => Some("zero"),
            PluralCategory::One => Some("one"),
            PluralCategory::Two => Some("two"),
            PluralCategory::Few => Some("few"),
            PluralCategory::Many if !many_is_marginal => Some("many"),
            _ => None,
        })
        .filter(|category| !branches.iter().any(|(selector, _)| selector == category))
        .collect()
}

/// Rewrites the placeholders, tags and ICU-significant characters of the text of one message or plural form.
fn text(source: &str, in_plural: bool, options: &Options, notes: &mut Vec<String>) -> String {
    let characters: Vec<char> = source.chars().collect();
    let mut output = String::new();
    let mut index = 0;

    while index < characters.len() {
        let current = characters[index];
        let next = characters.get(index + 1).copied();

        match current {
            '{' | '}' => output.push_str(&format!("'{current}'")),
            '#' if in_plural => output.push_str("'#'"),
            '\'' => {
                let before_syntax = matches!(next, Some('{' | '}' | '\''))
                    || (in_plural && next == Some('#'))
                    || is_placeholder_start(&characters, index + 1);

                output.push_str(if before_syntax { "''" } else { "'" });
            }
            ':' if is_placeholder_start(&characters, index) => {
                let name: String = characters[index + 1..]
                    .iter()
                    .take_while(|character| character.is_ascii_alphanumeric() || **character == '_')
                    .collect();

                index += name.chars().count();

                if in_plural && name == options.count_name {
                    output.push('#');
                } else {
                    if name.starts_with(|character: char| character.is_ascii_uppercase()) {
                        notes.push(format!(
                            "`:{name}` capitalizes its value in Laravel, which ICU cannot do; it became `{{{name}}}`"
                        ));
                    }

                    output.push_str(&format!("{{{name}}}"));
                }
            }
            '<' => match tag(&characters[index..]) {
                Some((replacement, length)) => {
                    output.push_str(&replacement);
                    index += length - 1;
                }
                None => output.push('<'),
            },
            other => output.push(other),
        }

        index += 1;
    }

    output
}

/// `:name` starts a placeholder unless the colon follows a letter or digit (`https://`, `10:30`).
fn is_placeholder_start(characters: &[char], colon: usize) -> bool {
    characters.get(colon) == Some(&':')
        && characters
            .get(colon + 1)
            .is_some_and(|character| character.is_ascii_alphabetic() || *character == '_')
        && (colon == 0 || !characters[colon - 1].is_alphanumeric())
}

/// Recognizes `<0>`, `</0>` and `<0/>`, returning the named replacement and the length of the match.
fn tag(characters: &[char]) -> Option<(String, usize)> {
    let closing = characters.get(1) == Some(&'/');
    let digits_from = if closing { 2 } else { 1 };
    let digits: String = characters[digits_from..]
        .iter()
        .take_while(|character| character.is_ascii_digit())
        .collect();

    if digits.is_empty() {
        return None;
    }

    let after = digits_from + digits.len();
    let rest: String = characters[after..].iter().take(3).collect();

    if rest.starts_with('>') {
        let slash = if closing { "/" } else { "" };
        return Some((format!("<{slash}t{digits}>"), after + 1));
    }

    if !closing {
        let spaces = rest
            .chars()
            .take_while(|character| *character == ' ')
            .count();

        if rest[spaces..].starts_with("/>") {
            return Some((format!("<t{digits}></t{digits}>"), after + spaces + 2));
        }
    }

    None
}

/// Parses the `return [ … ];` of a PHP language file into nested JSON objects. Only literals are supported: strings
/// (single or double quoted), nested arrays (`[]` or `array()`) and integer keys.
pub fn parse_php(source: &str) -> Result<Value, String> {
    let mut parser = Php {
        source,
        position: 0,
    };

    parser.skip_filler();
    if parser.rest().starts_with("<?php") {
        parser.position += "<?php".len();
        parser.skip_filler();
    }

    if !parser.rest().starts_with("return") {
        return Err("expected `return [` at the start of the file".to_owned());
    }
    parser.position += "return".len();

    let value = parser.value()?;
    parser.skip_filler();

    if parser.rest().starts_with(';') {
        Ok(value)
    } else {
        Err(parser.error("expected `;` after the array"))
    }
}

struct Php<'a> {
    source: &'a str,
    position: usize,
}

impl<'a> Php<'a> {
    fn rest(&self) -> &'a str {
        &self.source[self.position..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let next = self.peek()?;
        self.position += next.len_utf8();
        Some(next)
    }

    fn error(&self, message: &str) -> String {
        let line = self.source[..self.position].matches('\n').count() + 1;
        format!("line {line}: {message}")
    }

    fn skip_filler(&mut self) {
        loop {
            let rest = self.rest();
            let trimmed = rest.trim_start();
            self.position += rest.len() - trimmed.len();

            if trimmed.starts_with("//") || (trimmed.starts_with('#') && !trimmed.starts_with("#["))
            {
                self.position += trimmed.find('\n').unwrap_or(trimmed.len());
            } else if trimmed.starts_with("/*") {
                self.position += trimmed.find("*/").map_or(trimmed.len(), |end| end + 2);
            } else {
                return;
            }
        }
    }

    fn value(&mut self) -> Result<Value, String> {
        self.skip_filler();

        let value = match self.peek() {
            Some('[') => {
                self.bump();
                self.array(']')?
            }
            Some('\'') => Value::String(self.single_quoted()?),
            Some('"') => Value::String(self.double_quoted()?),
            Some(character) if character.is_ascii_digit() || character == '-' => {
                Value::String(self.number())
            }
            _ if self.rest().starts_with("array") => {
                self.position += "array".len();
                self.skip_filler();

                if self.bump() != Some('(') {
                    return Err(self.error("expected `(` after `array`"));
                }

                self.array(')')?
            }
            _ => return Err(self.error("only string, number and array literals are supported")),
        };

        self.skip_filler();

        if matches!(self.peek(), Some('.' | '+' | '?')) {
            return Err(self.error("expressions such as concatenation are not supported"));
        }

        Ok(value)
    }

    fn array(&mut self, close: char) -> Result<Value, String> {
        let mut entries = Map::new();
        let mut next_index = 0_i64;

        loop {
            self.skip_filler();

            if self.peek() == Some(close) {
                self.bump();
                return Ok(Value::Object(entries));
            }

            let first = self.value()?;
            self.skip_filler();

            let (key, value) = if self.rest().starts_with("=>") {
                self.position += 2;

                let key = match first {
                    Value::String(key) => key,
                    _ => return Err(self.error("array keys must be strings or integers")),
                };

                if let Ok(number) = key.parse::<i64>() {
                    next_index = number + 1;
                }

                (key, self.value()?)
            } else {
                let key = next_index.to_string();
                next_index += 1;
                (key, first)
            };

            entries.insert(key, value);
            self.skip_filler();

            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(character) if character == close => {}
                _ => return Err(self.error("expected `,` or the end of the array")),
            }
        }
    }

    fn number(&mut self) -> String {
        let rest = self.rest();
        let length = rest
            .char_indices()
            .find(|(index, character)| {
                !(character.is_ascii_digit() || (*index == 0 && *character == '-'))
            })
            .map_or(rest.len(), |(index, _)| index);
        let number = rest[..length].to_owned();

        self.position += length;
        number
    }

    fn single_quoted(&mut self) -> Result<String, String> {
        self.bump();
        let mut output = String::new();

        loop {
            match self.bump() {
                Some('\'') => return Ok(output),
                Some('\\') => match self.peek() {
                    Some(escaped @ ('\\' | '\'')) => {
                        self.bump();
                        output.push(escaped);
                    }
                    _ => output.push('\\'),
                },
                Some(character) => output.push(character),
                None => return Err(self.error("unterminated string")),
            }
        }
    }

    fn double_quoted(&mut self) -> Result<String, String> {
        self.bump();
        let mut output = String::new();

        loop {
            match self.bump() {
                Some('"') => return Ok(output),
                Some('$') => return Err(self.error("variable interpolation is not supported")),
                Some('\\') => match self.bump() {
                    Some('n') => output.push('\n'),
                    Some('t') => output.push('\t'),
                    Some('r') => output.push('\r'),
                    Some(escaped @ ('\\' | '"' | '$')) => output.push(escaped),
                    Some('u') if self.peek() == Some('{') => {
                        self.bump();
                        let end = self
                            .rest()
                            .find('}')
                            .ok_or_else(|| self.error("unterminated \\u{…}"))?;
                        let code = u32::from_str_radix(&self.rest()[..end], 16)
                            .ok()
                            .and_then(char::from_u32)
                            .ok_or_else(|| self.error("invalid \\u{…} escape"))?;

                        self.position += end + 1;
                        output.push(code);
                    }
                    Some(other) => {
                        output.push('\\');
                        output.push(other);
                    }
                    None => return Err(self.error("unterminated string")),
                },
                Some(character) => output.push(character),
                None => return Err(self.error("unterminated string")),
            }
        }
    }
}
