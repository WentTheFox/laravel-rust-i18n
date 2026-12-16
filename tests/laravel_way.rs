use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel_rust_i18n::{STRINGS, Translator};
use serde_json::json;

struct Lang(PathBuf);

impl Lang {
    fn with(files: &[(&str, &str)]) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let directory = std::env::temp_dir().join(format!(
            "laravel-rust-i18n-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));

        for (path, contents) in files {
            let path = directory.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }

        Self(directory)
    }

    fn translator(&self) -> Translator {
        Translator::load(&self.0)
    }
}

impl Drop for Lang {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn whole_strings_come_from_the_locales_own_file() {
    let lang = Lang::with(&[(
        "de.json",
        r#"{ "Welcome back, {name}!": "Willkommen zurück, {name}!" }"#,
    )]);

    assert_eq!(
        lang.translator()
            .trans("de", "Welcome back, {name}!", &[("name", "Fuchs")]),
        "Willkommen zurück, Fuchs!"
    );
}

#[test]
fn an_untranslated_string_is_formatted_as_it_is() {
    let lang = Lang::with(&[("de.json", "{}")]);

    assert_eq!(
        lang.translator()
            .trans("de", "Goodbye, {name}. See you.", &[("name", "Fox")]),
        "Goodbye, Fox. See you."
    );
}

#[test]
fn strings_live_beside_namespaces() {
    let lang = Lang::with(&[
        ("de.json", r#"{ "Save": "Speichern" }"#),
        ("de/app.json", r#"{ "title": "Titel" }"#),
    ]);
    let translator = lang.translator();

    assert_eq!(translator.trans("de", "Save", &[]), "Speichern");
    assert_eq!(translator.trans("de", "app.title", &[]), "Titel");
}

#[test]
fn a_locale_file_that_is_not_an_object_is_skipped() {
    let lang = Lang::with(&[("de.json", "[]"), ("fr.json", "not json")]);

    assert_eq!(lang.translator().locales().count(), 0);
}

#[test]
fn strings_are_shared_as_a_namespace_even_if_only_one_locale_has_them() {
    let lang = Lang::with(&[
        ("de.json", r#"{ "Save": "Speichern" }"#),
        ("en/app.json", "{}"),
    ]);
    let translator = lang.translator();

    assert_eq!(
        translator.namespaces("de", &[STRINGS]),
        json!({ "*": { "Save": "Speichern" } })
    );
    assert_eq!(translator.namespaces("en", &[STRINGS]), json!({}));
}

#[test]
fn choices_are_icu_plurals_of_count() {
    let lang = Lang::with(&[(
        "ru/app.json",
        r#"{ "apples": "{count, plural, one {# яблоко у {name}} few {# яблока у {name}} many {# яблок у {name}} other {# яблока у {name}}}" }"#,
    )]);
    let translator = lang.translator();
    let choose =
        |count: u32| translator.trans_choice("ru", "app.apples", count, &[("name", "Лиса")]);

    assert_eq!(choose(1), "1 яблоко у Лиса");
    assert_eq!(choose(3), "3 яблока у Лиса");
    assert_eq!(choose(5), "5 яблок у Лиса");
    assert_eq!(choose(21), "21 яблоко у Лиса");
}

#[test]
fn a_pipe_is_not_a_plural() {
    let lang = Lang::with(&[("en/app.json", r#"{ "apples": "apple|apples" }"#)]);

    assert_eq!(
        lang.translator().trans_choice("en", "app.apples", 2, &[]),
        "apple|apples"
    );
}

#[test]
fn php_files_are_read_as_they_are() {
    let lang = Lang::with(&[(
        "en/auth.php",
        "<?php return ['hello' => 'Hello :name', 'nested' => ['braces' => 'a {b} c', 'pipe' => 'this | that']];",
    )]);
    let translator = lang.translator().with_php_files();

    assert_eq!(
        translator.trans("en", "auth.hello", &[("name", "Fox")]),
        "Hello Fox"
    );
    assert_eq!(translator.trans("en", "auth.nested.braces", &[]), "a {b} c");
    assert_eq!(
        translator.trans("en", "auth.nested.pipe", &[]),
        "this | that"
    );
}

#[test]
fn pipe_plurals_in_php_files_are_left_out() {
    let lang = Lang::with(&[(
        "en/app.php",
        "<?php return ['days' => ':count day|:count days', 'items' => '{0} none|[1,*] some', 'kept' => 'kept'];",
    )]);
    let translator = lang.translator().with_php_files();

    assert_eq!(translator.message("en", "app.days"), None);
    assert_eq!(translator.message("en", "app.items"), None);
    assert_eq!(translator.message("en", "app.kept"), Some("kept"));
}

#[test]
fn json_wins_over_php() {
    let lang = Lang::with(&[
        ("en/app.php", "<?php return ['title' => 'From PHP'];"),
        ("en/app.json", r#"{ "title": "From JSON" }"#),
    ]);

    assert_eq!(
        lang.translator()
            .with_php_files()
            .trans("en", "app.title", &[]),
        "From JSON"
    );
}

#[test]
fn a_php_file_that_cannot_be_read_is_skipped() {
    let lang = Lang::with(&[("en/app.php", "<?php return some_function();")]);

    assert_eq!(lang.translator().with_php_files().locales().count(), 0);
}

#[test]
fn package_translations_carry_the_packages_name() {
    let lang = Lang::with(&[]);
    let translator = lang.translator().with_package(
        "billing",
        [
            (
                "en",
                "invoice",
                r#"{ "paid": "Paid by {name}", "due": "Due" }"#,
            ),
            ("de", "invoice", r#"{ "paid": "Bezahlt von {name}" }"#),
        ],
    );

    assert_eq!(
        translator.trans("de", "billing::invoice.paid", &[("name", "Fox")]),
        "Bezahlt von Fox"
    );
    assert_eq!(translator.trans("de", "billing::invoice.due", &[]), "Due");
    assert_eq!(
        translator.namespaces("de", &["billing::invoice"]),
        json!({ "billing::invoice": { "paid": "Bezahlt von {name}", "due": "Due" } })
    );
}

#[test]
fn the_application_overrides_a_packages_translations() {
    let lang = Lang::with(&[(
        "vendor/billing/en/invoice.json",
        r#"{ "due": "Please pay" }"#,
    )]);
    let translator = lang.translator().with_package(
        "billing",
        [("en", "invoice", r#"{ "paid": "Paid", "due": "Due" }"#)],
    );

    assert_eq!(
        translator.trans("en", "billing::invoice.due", &[]),
        "Please pay"
    );
    assert_eq!(translator.trans("en", "billing::invoice.paid", &[]), "Paid");
}

#[test]
fn invalid_package_translations_are_skipped() {
    let lang = Lang::with(&[]);
    let translator = lang
        .translator()
        .with_package("billing", [("en", "invoice", "nope")]);

    assert_eq!(translator.message("en", "billing::invoice.paid"), None);
}

#[test]
fn php_files_are_only_read_when_asked_for() {
    let lang = Lang::with(&[("en/auth.php", "<?php return ['failed' => 'Nope'];")]);

    assert_eq!(lang.translator().message("en", "auth.failed"), None);
}

#[test]
fn a_laravel_string_file_has_its_placeholders_read() {
    let lang = Lang::with(&[("de.json", r#"{ "Hello :name": "Hallo :name" }"#)]);

    assert_eq!(
        lang.translator()
            .trans("de", "Hello :name", &[("name", "Fuchs")]),
        "Hallo Fuchs"
    );
}

#[test]
fn pipe_plurals_in_a_laravel_string_file_are_left_out() {
    let lang = Lang::with(&[(
        "de.json",
        r#"{ "(and :count more errors)": "(und :count weiterer Fehler)|(und :count weitere Fehler)", "Save": "Speichern" }"#,
    )]);
    let translator = lang.translator();

    assert_eq!(translator.message("de", "(and :count more errors)"), None);
    assert_eq!(translator.message("de", "Save"), Some("Speichern"));
}

#[test]
fn json_files_that_are_not_named_after_a_locale_are_not_locales() {
    let lang = Lang::with(&[
        ("de.json", r#"{ "Save": "Speichern" }"#),
        ("pt_BR.json", r#"{ "Save": "Salvar" }"#),
        ("config.json", r#"{ "de": "German" }"#),
        ("php_de.json", r#"{ "auth.failed": "Nein" }"#),
    ]);
    let translator = lang.translator();

    let mut locales: Vec<&str> = translator.locales().collect();
    locales.sort_unstable();
    assert_eq!(locales, ["de", "pt_BR"]);
}

#[test]
fn a_leftover_string_file_does_not_make_a_locale_available() {
    let lang = Lang::with(&[
        ("de/app.json", r#"{ "hi": "Hallo" }"#),
        ("ta.json", r#"{ "Save": "சேமி" }"#),
    ]);

    assert_eq!(lang.translator().resolve_locale(Some("ta, de;q=0.8")), "de");
}

#[test]
fn string_files_are_locales_in_an_app_that_translates_with_them_alone() {
    let lang = Lang::with(&[("ta.json", r#"{ "Save": "சேமி" }"#)]);

    assert_eq!(lang.translator().resolve_locale(Some("ta")), "ta");
}
