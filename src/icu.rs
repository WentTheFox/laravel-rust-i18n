//! Enough of ICU MessageFormat to rewrite the messages of version 0.9 and earlier in the framework's format.

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Node {
    Text(String),
    /// `{name}`
    Argument(String),
    /// `#` inside a plural
    Number,
    Plural {
        name: String,
        forms: Vec<(String, Vec<Node>)>,
    },
}

/// Parses a message, or says which part of it has no counterpart in the framework's format.
pub(crate) fn parse(message: &str) -> Result<Vec<Node>, String> {
    let characters: Vec<char> = message.chars().collect();
    let mut position = 0;
    let nodes = nodes(&characters, &mut position, false)?;

    if position < characters.len() {
        return Err("has a `}` without a `{`".to_owned());
    }

    Ok(nodes)
}

fn nodes(characters: &[char], position: &mut usize, in_plural: bool) -> Result<Vec<Node>, String> {
    let mut nodes = Vec::new();
    let mut text = String::new();
    let flush = |text: &mut String, nodes: &mut Vec<Node>| {
        if !text.is_empty() {
            nodes.push(Node::Text(std::mem::take(text)));
        }
    };

    while let Some(&current) = characters.get(*position) {
        match current {
            '}' => break,
            '{' => {
                *position += 1;
                flush(&mut text, &mut nodes);
                nodes.push(argument(characters, position)?);
            }
            '#' if in_plural => {
                *position += 1;
                flush(&mut text, &mut nodes);
                nodes.push(Node::Number);
            }
            '\'' => quoted(characters, position, in_plural, &mut text),
            other => {
                *position += 1;
                text.push(other);
            }
        }
    }

    flush(&mut text, &mut nodes);
    Ok(nodes)
}

/// An apostrophe: `''` is one, and before syntax it starts literal text that ends at the next single one.
fn quoted(characters: &[char], position: &mut usize, in_plural: bool, text: &mut String) {
    *position += 1;

    match characters.get(*position) {
        Some('\'') => {
            text.push('\'');
            *position += 1;
        }
        Some(&next) if matches!(next, '{' | '}' | '<') || (in_plural && next == '#') => {
            while let Some(&current) = characters.get(*position) {
                *position += 1;

                if current != '\'' {
                    text.push(current);
                } else if characters.get(*position) == Some(&'\'') {
                    text.push('\'');
                    *position += 1;
                } else {
                    break;
                }
            }
        }
        _ => text.push('\''),
    }
}

fn argument(characters: &[char], position: &mut usize) -> Result<Node, String> {
    let name = word(characters, position, &[',', '}']);

    match characters.get(*position) {
        Some('}') => {
            *position += 1;
            Ok(Node::Argument(name))
        }
        Some(',') => {
            *position += 1;
            let kind = word(characters, position, &[',', '}']);

            if kind != "plural" {
                return Err(format!("uses `{kind}`, which the framework cannot format"));
            }

            *position += 1;
            let mut forms = Vec::new();

            loop {
                let selector = word(characters, position, &['{', '}']);

                match characters.get(*position) {
                    Some('{') => {
                        if selector.starts_with("offset:") {
                            return Err(
                                "uses a plural `offset`, which the framework cannot format"
                                    .to_owned(),
                            );
                        }

                        *position += 1;
                        forms.push((selector, nodes(characters, position, true)?));

                        if characters.get(*position) != Some(&'}') {
                            return Err("has an unclosed plural form".to_owned());
                        }
                        *position += 1;
                    }
                    Some('}') => {
                        *position += 1;
                        return Ok(Node::Plural { name, forms });
                    }
                    _ => return Err("has an unclosed plural".to_owned()),
                }
            }
        }
        _ => Err("has an unclosed `{`".to_owned()),
    }
}

fn word(characters: &[char], position: &mut usize, ends: &[char]) -> String {
    let start = *position;

    while characters
        .get(*position)
        .is_some_and(|character| !ends.contains(character))
    {
        *position += 1;
    }

    characters[start..*position]
        .iter()
        .collect::<String>()
        .trim()
        .to_owned()
}
