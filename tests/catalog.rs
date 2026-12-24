use laravel_rust_i18n::{Catalogs, EVERYTHING};
use serde_json::json;

fn catalogs() -> Catalogs {
    Catalogs::load(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/shared"
    ))
}

#[test]
fn a_namespace_is_filled_in_from_the_fallback() {
    assert_eq!(
        catalogs().share("ru", "en", &["files"]),
        json!({
            "files.count": { "=0": "No files", "one": ":count file", "other": ":count files", "locale": "en" },
            "files.terms": "Read the <t1>terms of :name</t1>",
        })
    );
}

#[test]
fn a_region_reads_its_language_before_the_fallback() {
    let shared = catalogs().share("pt-BR", "en", &["nav", "files"]);

    assert_eq!(shared["nav.home"], "Página inicial");
    assert_eq!(shared["files.count"]["locale"], "pt");
}

#[test]
fn a_locales_own_plural_is_not_marked() {
    let shared = catalogs().share("pt", "en", &["files"]);

    assert_eq!(shared["files.count"].get("locale"), None);
}

#[test]
fn only_the_asked_namespaces_are_shared_unless_everything_is() {
    let catalogs = catalogs();

    assert_eq!(catalogs.share("en", "en", &["na", "Saved"]), json!({}));
    assert_eq!(
        catalogs.share("en", "en", &[EVERYTHING])["Saved."],
        "Saved."
    );
}

#[test]
fn a_message_is_read_in_any_language() {
    let catalogs = catalogs();

    assert_eq!(catalogs.get("ru", "en", "nav.home"), Some("Главная"));
    assert_eq!(
        catalogs.get("ru", "en", "files.count"),
        Some(":count files")
    );
    assert_eq!(catalogs.get("ru", "en", "nav.missing"), None);
}

#[test]
fn a_missing_directory_shares_nothing() {
    assert_eq!(
        Catalogs::load("tests/nowhere").share("en", "en", &[EVERYTHING]),
        json!({})
    );
}
