use std::fs;
use std::path::PathBuf;

use laravel_rust_i18n::convert::Options;
use laravel_rust_i18n::crowdin::{merge, split};
use serde_json::{Value, json};

fn directory(name: &str, files: &[(&str, String)]) -> PathBuf {
    let directory =
        std::env::temp_dir().join(format!("laravel-rust-i18n-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();

    for (file, contents) in files {
        fs::write(directory.join(file), contents).unwrap();
    }

    directory
}

fn json(path: PathBuf) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn english() -> Value {
    json!({
        "nav.home": "Home",
        "days": { "one": ":count day", "other": ":count days" },
        "it's": { "one": "it's \"one\" & <t0>more</t0>", "other": " @ all\n" },
    })
}

#[test]
fn plurals_go_to_an_android_file_and_the_rest_stays_json() {
    let lang = directory(
        "split-lang",
        &[
            ("en.json", english().to_string()),
            (
                "ru.json",
                json!({ "nav.home": "Дом", "days": { "few": ":count дня", "other": ":count дней" } })
                    .to_string(),
            ),
            ("ja.json", json!({ "days": ":count日" }).to_string()),
        ],
    );
    let out = directory("split-out", &[]);

    let report = split(&lang, &out, &Options::default()).unwrap();

    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(json(out.join("en.json")), json!({ "nav.home": "Home" }));
    assert_eq!(json(out.join("ru.json")), json!({ "nav.home": "Дом" }));
    let russian = fs::read_to_string(out.join("ru.xml")).unwrap();
    assert!(russian.contains(r#"<plurals name="days">"#), "{russian}");
    assert!(russian.contains(r#"<item quantity="few">:count дня</item>"#));
    let japanese = fs::read_to_string(out.join("ja.xml")).unwrap();
    assert!(japanese.contains(r#"<item quantity="other">:count日</item>"#));
    let source = fs::read_to_string(out.join("en.xml")).unwrap();
    assert!(source.contains(r#"<plurals name="it's">"#), "{source}");
    assert!(source.contains(r#"it\'s \"one\" &amp; &lt;t0&gt;more&lt;/t0&gt;"#));
    assert!(source.contains(r#"<item quantity="other">" @ all\n"</item>"#));
}

#[test]
fn forms_the_source_language_does_not_use_are_not_sent() {
    let lang = directory(
        "unused-lang",
        &[(
            "en.json",
            json!({ "days": { "=0": "today", "few": "a few", "many": "days", "one": "day", "other": "days" } })
                .to_string(),
        )],
    );
    let out = directory("unused-out", &[]);

    let report = split(&lang, &out, &Options::default()).unwrap();

    let source = fs::read_to_string(out.join("en.xml")).unwrap();
    assert_eq!(source.matches("<item").count(), 2, "{source}");
    // `many` says what `other` does, so nothing is lost with it
    assert_eq!(report.warnings.len(), 2, "{:?}", report.warnings);
}

#[test]
fn what_crowdin_sends_back_becomes_the_language_file() {
    let lang = directory("merge-lang", &[("en.json", english().to_string())]);
    let out = directory(
        "merge-out",
        &[
            ("en.json", "{}".to_owned()),
            ("ru.json", json!({ "nav.home": "Дом" }).to_string()),
            (
                "ru.xml",
                r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <plurals name="days">
        <item quantity="one">:count день</item>
        <item quantity="few">:count дня</item>
        <item quantity="many">:count дней</item>
        <item quantity="other">:count days</item>
    </plurals>
    <plurals name="it's">
        <item quantity="one">it\'s \"one\" &amp; <t0>more</t0></item>
        <item quantity="few">" @ all\n"</item>
        <item quantity="many">" @ all\n"</item>
        <item quantity="other">" @ all\n"</item>
    </plurals>
</resources>
"#
                .to_owned(),
            ),
        ],
    );

    merge(&out, &lang, &Options::default()).unwrap();

    let russian = json(lang.join("ru.json"));
    assert_eq!(
        russian,
        json!({
            "nav.home": "Дом",
            "days": { "one": ":count день", "few": ":count дня", "many": ":count дней", "other": ":count days" },
        }),
    );
    // Untouched: `it's` had no form of its own
    assert_eq!(json(lang.join("en.json")), english());
}

#[test]
fn a_split_language_merges_back_as_it_was() {
    let french = json!({
        "nav.home": "Accueil",
        "days": { "one": ":count jour", "other": ":count jours" },
        "it's": { "one": "l'un \\ \"deux\" <t0>& plus</t0>", "other": "?tout\t " },
    });
    let lang = directory(
        "round-lang",
        &[
            ("en.json", english().to_string()),
            ("fr.json", french.to_string()),
        ],
    );
    let out = directory("round-out", &[]);

    split(&lang, &out, &Options::default()).unwrap();
    fs::remove_file(lang.join("fr.json")).unwrap();
    merge(&out, &lang, &Options::default()).unwrap();

    assert_eq!(json(lang.join("fr.json")), french);
}

#[test]
fn a_missing_plurals_file_is_an_error_rather_than_lost_plurals() {
    let lang = directory("missing-lang", &[("en.json", english().to_string())]);
    let out = directory("missing-out", &[("fr.json", "{}".to_owned())]);

    assert!(merge(&out, &lang, &Options::default()).is_err());
    assert!(!lang.join("fr.json").exists());
}
