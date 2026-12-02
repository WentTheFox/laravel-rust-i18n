use laravel_rust_i18n::{Translator, format};

fn translator() -> Translator {
    Translator::load(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/lang"))
}

#[test]
fn placeholders_are_replaced() {
    assert_eq!(
        translator().trans("en", "app.greeting", &[("name", "Fox")]),
        "Hello Fox"
    );
}

#[test]
fn locales_translate_their_own_messages() {
    assert_eq!(
        translator().trans("ru", "app.greeting", &[("name", "Лис")]),
        "Привет, Лис"
    );
}

#[test]
fn missing_keys_return_the_key() {
    assert_eq!(translator().trans("en", "app.nope", &[]), "app.nope");
}

#[test]
fn unknown_locales_and_missing_messages_fall_back_to_english() {
    let translator = translator();

    assert_eq!(translator.trans("xx", "app.nested.title", &[]), "Title");
    assert_eq!(
        translator.trans("ru", "app.nested.onlyEnglish", &[]),
        "English only"
    );
}

#[test]
fn the_default_locale_can_be_changed() {
    let translator = translator().with_default_locale("ru");

    assert_eq!(translator.trans("xx", "app.nested.title", &[]), "Заголовок");
    assert_eq!(translator.resolve_locale(None), "ru");
}

#[test]
fn a_missing_directory_gives_an_empty_translator() {
    let translator = Translator::load("/definitely/not/here");

    assert_eq!(translator.locales().count(), 0);
    assert_eq!(translator.trans("en", "app.greeting", &[]), "app.greeting");
}

#[test]
fn namespaces_merge_the_locale_over_english() {
    let shared = translator().namespaces("ru", &["app", "missing"]);

    assert_eq!(shared["app"]["greeting"], "Привет, {name}");
    assert_eq!(shared["app"]["nested"]["title"], "Заголовок");
    assert_eq!(shared["app"]["nested"]["onlyEnglish"], "English only");
    assert!(shared.get("missing").is_none());
}

#[test]
fn the_locale_is_chosen_from_accept_language() {
    let translator = translator();

    assert_eq!(translator.resolve_locale(None), "en");
    assert_eq!(
        translator.resolve_locale(Some("ru-RU,ru;q=0.9,en;q=0.5")),
        "ru"
    );
    assert_eq!(translator.resolve_locale(Some("xx-YY, en;q=0.5")), "en");
    assert_eq!(translator.resolve_locale(Some("*")), "en");
}

#[test]
fn quality_weights_decide_between_available_locales() {
    let translator = translator();

    assert_eq!(translator.resolve_locale(Some("en;q=0.5, ru;q=0.9")), "ru");
    assert_eq!(translator.resolve_locale(Some("ru;q=0, en")), "en");
}

#[test]
fn region_tags_find_underscored_directories_ignoring_case() {
    let translator = translator();

    assert_eq!(translator.resolve_locale(Some("pt-BR")), "pt_BR");
    assert_eq!(translator.resolve_locale(Some("pt-br")), "pt_BR");
    assert_eq!(translator.resolve_locale(Some("ru-UA")), "ru");
}

#[test]
fn plurals_use_cldr_categories() {
    let message = "{count, plural, one {# файл} few {# файла} many {# файлов} other {# файла}}";

    assert_eq!(format("ru", message, &[("count", "1")]), "1 файл");
    assert_eq!(format("ru", message, &[("count", "3")]), "3 файла");
    assert_eq!(format("ru", message, &[("count", "5")]), "5 файлов");
    assert_eq!(format("ru", message, &[("count", "21")]), "21 файл");

    let arabic =
        "{n, plural, zero {لا شيء} one {واحد} two {اثنان} few {# قليل} many {# كثير} other {# آخر}}";

    assert_eq!(format("ar", arabic, &[("n", "0")]), "لا شيء");
    assert_eq!(format("ar", arabic, &[("n", "2")]), "اثنان");
    assert_eq!(format("ar", arabic, &[("n", "7")]), "7 قليل");
    assert_eq!(format("ar", arabic, &[("n", "11")]), "11 كثير");
}

#[test]
fn exact_matches_win_over_categories() {
    let message = "{count, plural, =0 {no files} one {# file} other {# files}}";

    assert_eq!(format("en", message, &[("count", "0")]), "no files");
    assert_eq!(format("en", message, &[("count", "1")]), "1 file");
}

#[test]
fn apostrophes_only_quote_braces() {
    assert_eq!(
        format("en", "Discord's {name}", &[("name", "bot")]),
        "Discord's bot"
    );
    assert_eq!(format("en", "It''s '{literal}'", &[]), "It's {literal}");
}

#[test]
fn unsupported_or_broken_messages_are_returned_as_written() {
    assert_eq!(
        format("en", "{count, plural, one {# day}", &[("count", "1")]),
        "{count, plural, one {# day}"
    );
    assert_eq!(
        format("en", "{when, date, short}", &[]),
        "{when, date, short}"
    );
    assert_eq!(format("en", "Hello {name}", &[]), "Hello {name}");
}

fn combined() -> Translator {
    Translator::load(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/lang-combined"
    ))
}

#[test]
fn the_top_level_keys_of_the_combined_file_are_namespaces() {
    assert_eq!(
        combined().trans("en", "app.greeting", &[("name", "Fox")]),
        "Hello Fox"
    );
    assert_eq!(
        combined().trans("en", "app.files", &[("count", "3")]),
        "3 files"
    );
    assert_eq!(
        combined().namespaces("en", &["app"])["app"]["greeting"],
        "Hello {name}"
    );
}

#[test]
fn a_locale_in_one_file_falls_back_to_the_default_locale_per_key() {
    assert_eq!(
        combined().trans("ru", "app.greeting", &[("name", "Лис")]),
        "Привет, Лис"
    );
    assert_eq!(
        combined().trans("ru", "app.files", &[("count", "2")]),
        "2 files"
    );
    assert_eq!(
        combined().namespaces("ru", &["app"])["app"]["files"],
        "{count, plural, one {# file} other {# files}}"
    );
}

#[test]
fn a_namespace_with_its_own_file_wins_over_the_combined_file() {
    assert_eq!(
        combined().trans("en", "shared.origin", &[]),
        "from shared.json"
    );
}

#[test]
fn locales_are_spelled_as_language_tags() {
    assert_eq!(Translator::language_tag("pt_BR"), "pt-BR");
    assert_eq!(Translator::language_tag("sr_Latn_RS"), "sr-Latn-RS");
    assert_eq!(Translator::language_tag("en"), "en");
}
