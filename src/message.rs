use std::collections::HashMap;

use formatjs_icu_messageformat::{IcuMessageFormat, MessageFormatElement, Part, Value};

pub type Args<'a> = &'a [(&'a str, &'a str)];

/// Formats an ICU MessageFormat string. Supported syntax: `{name}`, `plural` (with `=N`, `offset:` and CLDR
/// categories), `select`, `selectordinal`, `number` (named styles and `::` skeletons), `date`, `time`, nested
/// arguments, `#` and `'` quoting. A message this formatter cannot parse or format is returned as written.
pub fn format(locale: &str, message: &str, args: Args) -> String {
    let parsed = match IcuMessageFormat::try_new(message) {
        Ok(parsed) => parsed,
        Err(error) => {
            tracing::warn!(message, %error, "invalid ICU message");
            return message.to_owned();
        }
    };

    let mut placeholders = Vec::new();
    let mut numeric = Vec::new();
    let mut tags = Vec::new();
    collect(parsed.get_ast(), &mut placeholders, &mut numeric, &mut tags);

    let mut values: HashMap<String, Value<String>> = args
        .iter()
        .map(|(name, value)| {
            let value = if numeric.iter().any(|argument| argument == name) {
                value_from_str(value)
            } else {
                Value::String((*value).to_owned())
            };

            ((*name).to_owned(), value)
        })
        .collect();

    for name in placeholders {
        values
            .entry(name.clone())
            .or_insert_with(|| Value::String(format!("{{{name}}}")));
    }

    // Rich-text tags are kept as written on the server and rendered by the frontend
    for tag in tags {
        values.insert(tag.clone(), passthrough_tag(tag));
    }

    let locale = locale.replace('_', "-");

    match parsed.format_to_string(&locale, &values) {
        Ok(formatted) => formatted,
        Err(error) => {
            tracing::warn!(message, locale = %locale, %error, "could not format ICU message");
            message.to_owned()
        }
    }
}

/// Arguments of `plural`, `selectordinal`, `number` and `date`/`time` are numbers; a numeric string becomes a
/// number (or Unix epoch milliseconds for dates and times). Other arguments stay strings, so leading zeros and
/// signs in `{values}` reach the output untouched.
fn value_from_str(value: &str) -> Value<String> {
    if let Ok(integer) = value.parse::<i64>() {
        return Value::Integer(integer);
    }
    if let Ok(unsigned) = value.parse::<u64>() {
        return Value::Unsigned(unsigned);
    }
    if let Ok(number) = value.parse::<f64>()
        && number.is_finite()
    {
        return Value::Number(number);
    }

    Value::String(value.to_owned())
}

fn collect(
    elements: &[MessageFormatElement],
    placeholders: &mut Vec<String>,
    numeric: &mut Vec<String>,
    tags: &mut Vec<String>,
) {
    for element in elements {
        match element {
            MessageFormatElement::Argument(argument) => placeholders.push(argument.value.clone()),
            MessageFormatElement::Number(number) => numeric.push(number.value.clone()),
            MessageFormatElement::Date(date) => numeric.push(date.value.clone()),
            MessageFormatElement::Time(time) => numeric.push(time.value.clone()),
            MessageFormatElement::Plural(plural) => {
                numeric.push(plural.value.clone());
                for option in plural.options.values() {
                    collect(&option.value, placeholders, numeric, tags);
                }
            }
            MessageFormatElement::Select(select) => {
                for option in select.options.values() {
                    collect(&option.value, placeholders, numeric, tags);
                }
            }
            MessageFormatElement::Tag(tag) => {
                tags.push(tag.value.clone());
                collect(&tag.children, placeholders, numeric, tags);
            }
            _ => {}
        }
    }
}

fn passthrough_tag(name: String) -> Value<String> {
    Value::tag(move |parts| {
        let mut rendered = Vec::with_capacity(parts.len() + 2);
        rendered.push(Part::Literal(format!("<{name}>")));
        rendered.extend(parts);
        rendered.push(Part::Literal(format!("</{name}>")));

        Ok(rendered)
    })
}
