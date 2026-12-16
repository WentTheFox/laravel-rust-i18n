//! Validation messages in the visitor's language.
//!
//! The framework words its messages in English while validating and has no hook for that, so this matches each message
//! against the framework's templates and formats the application's ICU message for the rule instead, from the `validation`
//! namespace. A message that matches nothing is looked up as a whole string.

use laravel::errors::Errors;
use laravel::http::{IntoResponse, Json, Redirect, StatusCode};
use laravel::validation::InvalidInput;
use serde_json::json;

use super::validation_messages::TEMPLATES;
use crate::Translator;

pub(super) fn register(errors: &mut Errors) {
    errors.render(|error: &InvalidInput, request, status| {
        if status != StatusCode::UNPROCESSABLE_ENTITY {
            return None;
        }

        let translator = super::translator();
        let locale = super::locale();
        let (translated, changed) = translate(translator, &locale, error);
        // Nothing to say differently, so the framework renders its own response
        if !changed {
            return None;
        }

        if request.expects_json() {
            let body = json!({ "message": summary(translator, &locale, &translated), "errors": translated });

            return Some((status, Json(body)).into_response());
        }

        request.session().ok()?;

        Some(
            Redirect::back()
                .with_errors(&translated)
                .with_input(request)
                .into_response(),
        )
    });
}

fn translate(
    translator: &Translator,
    locale: &str,
    invalid: &InvalidInput,
) -> (InvalidInput, bool) {
    let mut translated = InvalidInput::new();
    let mut changed = false;

    if invalid.form() != "default" {
        translated = translated.for_form(invalid.form());
    }

    for (field, messages) in invalid.errors() {
        for message in messages {
            let localized = message_in(translator, locale, message);
            changed |= localized.is_some();
            translated.add(field, localized.unwrap_or_else(|| message.clone()));
        }
    }

    (translated, changed)
}

fn message_in(translator: &Translator, locale: &str, message: &str) -> Option<String> {
    for (template, rules) in TEMPLATES {
        let Some(captured) = capture(template, message) else {
            continue;
        };
        let Some(key) = rules
            .iter()
            .map(|rule| format!("validation.{rule}"))
            .find(|key| translator.message(locale, key).is_some())
        else {
            // A looser template would match too, with the rest of this message as one of its values
            break;
        };

        let values: Vec<(&str, String)> = captured
            .into_iter()
            .map(|(name, value)| match name {
                "attribute" | "other" => (name, label(translator, locale, value)),
                _ => (name, value.to_owned()),
            })
            .collect();
        let args: Vec<(&str, &str)> = values
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect();

        return Some(translator.trans(locale, &key, &args));
    }

    translator
        .message(locale, message)
        .map(|_| translator.trans(locale, message, &[]))
}

/// A field's name in the visitor's language, from `validation.attributes`.
fn label(translator: &Translator, locale: &str, attribute: &str) -> String {
    let key = format!("validation.attributes.{}", attribute.replace(' ', "_"));

    match translator.message(locale, &key) {
        Some(_) => translator.trans(locale, &key, &[]),
        None => attribute.to_owned(),
    }
}

/// The values of the `:placeholders` of `template` if `message` is that template filled in.
fn capture<'t, 'm>(template: &'t str, message: &'m str) -> Option<Vec<(&'t str, &'m str)>> {
    let Some(colon) = placeholder_at(template) else {
        return (template == message).then(Vec::new);
    };
    let rest = message.strip_prefix(&template[..colon])?;
    let after = &template[colon + 1..];
    let end = after
        .find(|character: char| !character.is_ascii_lowercase())
        .unwrap_or(after.len());
    let (name, tail) = after.split_at(end);

    // Every split that leaves a value, shortest first, until the rest of the template fits
    rest.char_indices()
        .map(|(index, _)| index)
        .skip(1)
        .chain([rest.len()])
        .filter(|&split| split > 0)
        .find_map(|split| {
            let mut captured = capture(tail, &rest[split..])?;
            captured.insert(0, (name, &rest[..split]));
            Some(captured)
        })
}

fn placeholder_at(template: &str) -> Option<usize> {
    template
        .match_indices(':')
        .map(|(index, _)| index)
        .find(|index| {
            template[index + 1..].starts_with(|character: char| character.is_ascii_lowercase())
        })
}

/// The message of the whole response: the first error, and how many more there are.
fn summary(translator: &Translator, locale: &str, invalid: &InvalidInput) -> String {
    let mut messages = invalid.errors().values().flatten();
    let first = messages.next().cloned().unwrap_or_default();
    let more = messages.count();

    if more == 0
        || translator
            .message(locale, "validation.more_errors")
            .is_none()
    {
        return invalid.to_string();
    }

    let suffix = translator.trans_choice(locale, "validation.more_errors", more, &[]);

    format!("{first} {suffix}")
}

#[cfg(test)]
mod tests {
    use super::capture;

    #[test]
    fn placeholders_are_read_back_out_of_a_message() {
        assert_eq!(
            capture(
                "The :attribute field must be between :min and :max.",
                "The age field must be between 18 and 99."
            ),
            Some(vec![("attribute", "age"), ("min", "18"), ("max", "99")])
        );
    }

    #[test]
    fn a_template_without_placeholders_matches_only_itself() {
        assert_eq!(
            capture("The password is incorrect.", "The password is incorrect."),
            Some(vec![])
        );
        assert_eq!(capture("The password is incorrect.", "Nope"), None);
    }

    #[test]
    fn a_placeholder_needs_a_value() {
        assert_eq!(
            capture(
                "The :attribute field is required.",
                "The  field is required."
            ),
            None
        );
    }
}
