use std::fs;
use std::path::PathBuf;

use laravel_rust_i18n::convert::Options;
use laravel_rust_i18n::upgrade::{message, upgrade_directory};
use serde_json::{Value, json};

fn directory(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);

    for (path, content) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    root
}

fn json_file(path: PathBuf) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn quiet(source: &str) -> Value {
    message(source, |note| panic!("{source}: {note}"))
}

fn notes(source: &str) -> Vec<String> {
    let mut notes = Vec::new();
    message(source, |note| notes.push(note));
    notes
}

#[test]
fn placeholders_and_quoting() {
    assert_eq!(quiet("Hello {name}!"), "Hello :name!");
    assert_eq!(
        quiet("It's '{literal}' and ''quoted''"),
        "It's {literal} and 'quoted'"
    );
    assert_eq!(quiet("<t1>{name}</t1>"), "<t1>:name</t1>");
}

#[test]
fn a_plural_repeats_the_text_around_it() {
    assert_eq!(
        quiet("In {count, plural, =0 {no time} one {# day} other {# days}}, {name}"),
        json!({ "=0": "In no time, :name", "one": "In :count day, :name", "other": "In :count days, :name" })
    );
}

#[test]
fn what_cannot_be_rewritten_is_reported() {
    for source in [
        "{gender, select, male {He} other {They}}",
        "{n, number}",
        "{count, plural, offset:1 other {#}}",
        "{count, plural, one {a} other {b}} {count, plural, one {c} other {d}}",
        "{unclosed",
        "closed}",
        "{value}s",
        "{n, plural, one {#} other {#}}",
    ] {
        assert!(!notes(source).is_empty(), "{source}");
    }
    assert_eq!(message("{n, number}", |_| {}), "{n, number}");
}

#[test]
fn a_directory_is_merged_into_one_file_per_language() {
    let root = directory(
        "upgrade",
        &[
            (
                "en.json",
                r#"{ "Save": "Save", "(and :count more errors)": "(and :count more error)|(and :count more errors)" }"#,
            ),
            (
                "en/_index.json",
                r##"{
                    "nav": { "home": "Home" },
                    "files": { "count": "{count, plural, one {# file} other {# files}}" },
                    "validation": {
                        "required": "The {attribute} field is required.",
                        "min_length": "At least {min} characters.",
                        "min_items": "At least {min, plural, one {# item} other {# items}}.",
                        "attributes": { "display_name": "display name" },
                        "custom": { "taken": "Taken." }
                    }
                }"##,
            ),
            (
                "en/nav.json",
                r#"{ "home": "Start", "back": "Back to {page}" }"#,
            ),
            ("ru/_index.json", r#"{ "nav": { "home": "Главная" } }"#),
            ("config.json", r#"{ "version": 3 }"#),
            ("config/languages.json", r#"{ "en": {} }"#),
            ("fr/actions.php", "<?php return [];"),
        ],
    );

    let report = upgrade_directory(&root, &Options::default()).unwrap();

    assert_eq!(report.written.len(), 2);
    assert_eq!(report.warnings.len(), 2, "{:?}", report.warnings);
    assert!(!root.join("fr.json").exists());
    let english = json_file(root.join("en.json"));
    assert_eq!(english["Save"], "Save");
    assert_eq!(english["nav.home"], "Start");
    assert_eq!(english["nav.back"], "Back to :page");
    assert_eq!(
        english["files.count"],
        json!({
            "zero": ":count files",
            "one": ":count file",
            "two": ":count files",
            "few": ":count files",
            "many": ":count files",
            "other": ":count files",
        })
    );
    assert_eq!(
        english["(and :count more errors)"]["one"],
        "(and :count more error)"
    );
    assert_eq!(
        english["The :attribute field is required."],
        "The :attribute field is required."
    );
    assert_eq!(
        english["The :attribute field must be at least :min characters."],
        "At least :min characters."
    );
    assert_eq!(english["display name"], "display name");
    assert_eq!(
        english["The :attribute field must have at least :min items."],
        "At least :min items."
    );
    assert_eq!(english["validation.custom.taken"], "Taken.");
    assert_eq!(
        json_file(root.join("ru.json")),
        json!({ "nav.home": "Главная" })
    );
}
