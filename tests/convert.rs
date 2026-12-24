use std::fs;
use std::path::PathBuf;

use laravel_rust_i18n::convert::{Options, convert_directory, parse_php, value};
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

fn converted(locale: &str, message: &str) -> Value {
    value(locale, message, &Options::default(), &mut |_| {})
}

#[test]
fn placeholders_stay_and_tags_are_named() {
    assert_eq!(
        converted("en", "Hello :Name, <0>read</0> <1/> a|b"),
        "Hello :Name, <t0>read</t0> <t1></t1> a|b"
    );
}

#[test]
fn pipe_plurals_become_objects() {
    assert_eq!(
        converted("en", ":count day|:count days"),
        json!({ "one": ":count day", "other": ":count days" })
    );
    assert_eq!(
        converted("en", "{0} none|[1,2] few|[3,*] :count many"),
        json!({ "=0": "none", "=1": "few", "=2": "few", "other": ":count many" })
    );
    assert_eq!(
        converted("ru", ":count день|:count дня|:count дней"),
        json!({ "one": ":count день", "few": ":count дня", "many": ":count дней", "other": ":count дней" })
    );
}

#[test]
fn a_repeated_last_form_is_one_and_other() {
    assert_eq!(
        converted("de", ":count Tag|:count Tage|:count Tage"),
        json!({ "one": ":count Tag", "other": ":count Tage" })
    );
}

#[test]
fn what_cannot_be_converted_is_reported() {
    let mut notes = Vec::new();
    for message in [
        ":count a|:count b|:count c",
        "[1,100] many|:count more",
        "<0>unclosed",
    ] {
        value("en", message, &Options::default(), &mut |note| {
            notes.push(note)
        });
    }

    assert!(notes.len() >= 3, "{notes:?}");
}

#[test]
fn a_php_file_is_read_without_running_it() {
    let parsed =
        parse_php("<?php\n// comment\nreturn ['a' => \"b\\n\", 'list' => array('x', 2)];").unwrap();

    assert_eq!(
        parsed,
        json!({ "a": "b\n", "list": { "0": "x", "1": "2" } })
    );
    assert!(parse_php("<?php return ['a' => 'b' . 'c'];").is_err());
}

#[test]
fn a_directory_becomes_one_file_per_language() {
    let validation = |required: &str, label: &str| {
        format!(
            "<?php return ['required' => '{required}', 'min' => ['string' => 'At least :min.'], \
             'attributes' => ['user_name' => '{label}'], 'custom' => ['a' => ['b' => 'c']]];"
        )
    };
    let root = directory(
        "convert",
        &[
            (
                "in/en/validation.php",
                &validation("Required: :attribute", "user name"),
            ),
            ("in/en/nav.php", "<?php return ['home' => 'Home'];"),
            (
                "in/de/validation.php",
                &validation("Pflicht: :attribute", "Benutzername"),
            ),
            ("in/de/nav.php", "<?php return ['home' => 'Start'];"),
            ("in/de/skipped.php", "<?php return ['x' => 'y'];"),
            ("out/de.json", r#"{ "nav.home": "Kept" }"#),
        ],
    );
    let options = Options {
        skip: vec!["skipped".to_owned()],
        ..Options::default()
    };

    convert_directory(&root.join("in"), &root.join("out"), &options).unwrap();

    let german = json_file(root.join("out/de.json"));
    assert_eq!(
        german,
        json!({
            "nav.home": "Kept",
            "Required: :attribute": "Pflicht: :attribute",
            "At least :min.": "At least :min.",
            "user name": "Benutzername",
            "validation.custom.a.b": "c",
        })
    );
    assert_eq!(
        json_file(root.join("out/en.json"))["Required: :attribute"],
        "Required: :attribute"
    );
}
