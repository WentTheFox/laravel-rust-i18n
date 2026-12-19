use laravel_rust_i18n::format;

#[test]
fn select_picks_a_branch_and_falls_back_to_other() {
    let message = "{gender, select, female {her} male {his} other {their}}";

    assert_eq!(format("en", message, &[("gender", "female")]), "her");
    assert_eq!(format("en", message, &[("gender", "male")]), "his");
    assert_eq!(format("en", message, &[("gender", "unknown")]), "their");
}

#[test]
fn selectordinal_uses_the_locales_ordinal_rules() {
    let message =
        "You finished in {rank, selectordinal, one {#st} two {#nd} few {#rd} other {#th}} place!";

    assert_eq!(
        format("en", message, &[("rank", "1")]),
        "You finished in 1st place!"
    );
    assert_eq!(
        format("en", message, &[("rank", "2")]),
        "You finished in 2nd place!"
    );
    assert_eq!(
        format("en", message, &[("rank", "3")]),
        "You finished in 3rd place!"
    );
    assert_eq!(
        format("en", message, &[("rank", "11")]),
        "You finished in 11th place!"
    );
}

#[test]
fn plural_supports_offset_and_formats_the_pound_adjusted() {
    let message = "{likeCount, plural, offset:1 =0 {No one has liked this yet} =1 {You liked this} one {You and one other person liked this} other {You and # other people liked this}}";

    assert_eq!(
        format("en", message, &[("likeCount", "0")]),
        "No one has liked this yet"
    );
    assert_eq!(
        format("en", message, &[("likeCount", "1")]),
        "You liked this"
    );
    assert_eq!(
        format("en", message, &[("likeCount", "2")]),
        "You and one other person liked this"
    );
    assert_eq!(
        format("en", message, &[("likeCount", "25")]),
        "You and 24 other people liked this"
    );
}

#[test]
fn numbers_use_the_locales_formatting() {
    assert_eq!(
        format("en", "{n, number}", &[("n", "1234567.5")]),
        "1,234,567.5"
    );
    assert_eq!(
        format("de", "{n, number}", &[("n", "1234567.5")]),
        "1.234.567,5"
    );
    assert_eq!(format("en", "{n, number, ::integer}", &[("n", "42")]), "42");
    assert_eq!(format("en", "{n, number, integer}", &[("n", "2.5")]), "3");
    assert_eq!(
        format("en", "{n, number, ::percent .#}", &[("n", "0.166")]),
        "16.6%"
    );
    assert_eq!(
        format(
            "en",
            "{price, number, ::currency/USD .00}",
            &[("price", "79")]
        ),
        "USD\u{a0}79.00"
    );
}

#[test]
fn dates_and_times_are_formatted_by_the_locale() {
    // 2026-03-15T00:00:00Z as Unix epoch milliseconds
    let date = "1773532800000";

    assert_eq!(
        format("en", "{when, date, medium}", &[("when", date)]),
        "Mar 15, 2026"
    );
    assert_eq!(
        format("en", "{when, date, long}", &[("when", date)]),
        "March 15, 2026"
    );
    assert_eq!(
        format("de", "{when, date, long}", &[("when", date)]),
        "15. März 2026"
    );

    let time = format("en", "{when, time, short}", &[("when", date)]);
    assert!(time.contains("12:00") && time.contains("AM"), "{time}");
}

#[test]
fn nested_select_and_plural_arguments_work() {
    let message = "{actor} {gender, select, female {{fileCount, plural, =0 {did not share any files — check her profile} one {shared {fileCount, number, ::integer} file — view her upload} other {shared {fileCount, number, ::integer} files — see her uploads}}} male {{fileCount, plural, =0 {did not share any files — check his profile} one {shared {fileCount, number, ::integer} file — view his upload} other {shared {fileCount, number, ::integer} files — see his uploads}}} other {{fileCount, plural, =0 {did not share any files — check their profile} one {shared {fileCount, number, ::integer} file — view their upload} other {shared {fileCount, number, ::integer} files — see their uploads}}}}";

    assert_eq!(
        format(
            "en",
            message,
            &[("actor", "Alice"), ("gender", "female"), ("fileCount", "0")]
        ),
        "Alice did not share any files — check her profile"
    );
    assert_eq!(
        format(
            "en",
            message,
            &[("actor", "Bob"), ("gender", "male"), ("fileCount", "3")]
        ),
        "Bob shared 3 files — see his uploads"
    );
}

#[test]
fn apostrophes_and_literal_braces_follow_icu_quoting() {
    assert_eq!(
        format(
            "en",
            "It''s {count, plural, one {# file} other {# files}}.",
            &[("count", "2")]
        ),
        "It's 2 files."
    );
    assert_eq!(
        format("en", "Use '{'variable'}' to interpolate values.", &[]),
        "Use {variable} to interpolate values."
    );
}

#[test]
fn non_numeric_arguments_are_not_coerced() {
    assert_eq!(
        format(
            "en",
            "ZIP {zip}, code {code}",
            &[("zip", "01234"), ("code", "+5")]
        ),
        "ZIP 01234, code +5"
    );
}

#[test]
fn tags_are_kept_for_the_frontend() {
    assert_eq!(
        format("en", "Read <t1>terms</t1>, {name}", &[("name", "Fox")]),
        "Read <t1>terms</t1>, Fox"
    );
}

#[test]
fn underscored_locales_are_normalized() {
    assert_eq!(
        format(
            "pt_BR",
            "{count, plural, one {# arquivo} other {# arquivos}}",
            &[("count", "2")]
        ),
        "2 arquivos"
    );
}
