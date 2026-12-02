use laravel_rust_i18n::Translator;
use laravel_rust_i18n::convert::{
    Options, convert_directory, convert_file, convert_message, parse_php,
};
use laravel_rust_i18n::format;

fn convert(locale: &str, message: &str) -> (String, Vec<String>) {
    convert_message(locale, message, &Options::default())
}

#[test]
fn placeholders_use_braces() {
    assert_eq!(
        convert("en", "Hello :name, you have :max keys").0,
        "Hello {name}, you have {max} keys"
    );
}

#[test]
fn colons_inside_words_and_times_are_left_alone() {
    assert_eq!(
        convert("en", "See https://example.com at 10:30 :name").0,
        "See https://example.com at 10:30 {name}"
    );
}

#[test]
fn braces_and_apostrophes_are_quoted_for_icu() {
    let (converted, _) = convert("en", "Use {curly} and Discord's :name");

    assert_eq!(converted, "Use '{'curly'}' and Discord's {name}");
    assert_eq!(
        format("en", &converted, &[("name", "bot")]),
        "Use {curly} and Discord's bot"
    );
}

#[test]
fn an_apostrophe_before_a_placeholder_is_doubled() {
    let (converted, _) = convert("en", "the user':name");

    assert_eq!(format("en", &converted, &[("name", "x")]), "the user'x");
}

#[test]
fn positional_tags_become_named_tags() {
    assert_eq!(
        convert("en", "See <1>settings</1> or <0/> and <2 />").0,
        "See <t1>settings</t1> or <t0></t0> and <t2></t2>"
    );
}

#[test]
fn unbalanced_tags_are_flagged() {
    for message in [
        "<1>text<1>",
        "<1>text<1/>",
        "text</1>",
        "<1><2>text</1></2>",
    ] {
        let (_, notes) = convert("en", message);

        assert_eq!(notes.len(), 1, "{message}: {notes:?}");
    }

    for message in [
        "<1>a</1> and <2>b</2>",
        "<0/><1>x</1>",
        "<1>a <2>b</2></1>",
        "no tags",
    ] {
        assert!(convert("en", message).1.is_empty(), "{message}");
    }
}

#[test]
fn ordinary_angle_brackets_are_left_alone() {
    assert_eq!(
        convert("en", "1 < 2 and <b>bold</b>").0,
        "1 < 2 and <b>bold</b>"
    );
}

#[test]
fn two_plain_forms_become_one_and_other() {
    let (converted, notes) = convert("en", ":count day|:count days");

    assert_eq!(converted, "{count, plural, one {# day} other {# days}}");
    assert!(notes.is_empty());
    assert_eq!(format("en", &converted, &[("count", "1")]), "1 day");
    assert_eq!(format("en", &converted, &[("count", "5")]), "5 days");
}

#[test]
fn conditions_become_exact_matches_and_other() {
    let (converted, _) = convert("en", "{0} No keys|{1} One key|[2,*] :count keys");

    assert_eq!(
        converted,
        "{count, plural, =0 {No keys} =1 {One key} other {# keys}}"
    );
}

#[test]
fn a_short_finite_range_is_expanded() {
    let (converted, _) = convert("en", "[0,1] Few|[2,*] Many");

    assert_eq!(converted, "{count, plural, =0 {Few} =1 {Few} other {Many}}");
}

#[test]
fn two_forms_in_a_language_with_more_categories_are_flagged() {
    let (converted, notes) = convert("ru", ":count файл|:count файлов");

    assert_eq!(converted, "{count, plural, one {# файл} other {# файлов}}");
    assert_eq!(notes.len(), 1);
    assert!(notes[0].contains("few, many"), "{notes:?}");
}

#[test]
fn languages_with_one_and_other_are_not_flagged() {
    for locale in ["de", "en", "ja", "hu"] {
        assert!(
            convert(locale, ":count a|:count b").1.is_empty(),
            "{locale}"
        );
    }
}

#[test]
fn many_is_ignored_where_it_only_means_millions() {
    for locale in ["fr", "es", "it", "pt", "pt_BR", "ca"] {
        assert!(
            convert(locale, ":count a|:count b").1.is_empty(),
            "{locale}"
        );
    }
}

#[test]
fn three_slavic_forms_map_to_cldr_categories() {
    let (converted, notes) = convert("ru", ":count файл|:count файла|:count файлов");

    assert_eq!(
        converted,
        "{count, plural, one {# файл} few {# файла} many {# файлов} other {# файлов}}"
    );
    assert!(notes.is_empty(), "{notes:?}");

    // The converted message picks the same form Laravel's rule does
    for (count, expected) in [
        ("1", "1 файл"),
        ("3", "3 файла"),
        ("5", "5 файлов"),
        ("11", "11 файлов"),
        ("21", "21 файл"),
        ("22", "22 файла"),
    ] {
        assert_eq!(format("ru", &converted, &[("count", count)]), expected);
    }
}

#[test]
fn polish_has_its_own_few_rule() {
    let (converted, _) = convert("pl", ":count plik|:count pliki|:count plików");

    for (count, expected) in [
        ("1", "1 plik"),
        ("2", "2 pliki"),
        ("12", "12 plików"),
        ("22", "22 pliki"),
        ("5", "5 plików"),
    ] {
        assert_eq!(format("pl", &converted, &[("count", count)]), expected);
    }
}

#[test]
fn croatian_has_no_many_so_the_last_form_is_other() {
    let (converted, notes) = convert("hr", ":count a|:count b|:count c");

    assert_eq!(
        converted,
        "{count, plural, one {# a} few {# b} other {# c}}"
    );
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn arabic_maps_all_six_forms() {
    let (converted, notes) = convert("ar", "a|b|c|d|e|:count f");

    assert_eq!(
        converted,
        "{count, plural, zero {a} one {b} two {c} few {d} many {e} other {# f}}"
    );
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn a_form_count_without_a_known_mapping_is_kept_and_flagged() {
    let (converted, notes) = convert("cy", ":count a|:count b|:count c|:count d");

    assert_eq!(converted, "{count} a|{count} b|{count} c|{count} d");
    assert_eq!(notes.len(), 1);
}

#[test]
fn a_mismatched_form_count_is_kept_and_flagged() {
    let (converted, notes) = convert("ru", ":count a|:count b|:count c|:count d");

    assert_eq!(converted, "{count} a|{count} b|{count} c|{count} d");
    assert_eq!(notes.len(), 1);
}

#[test]
fn a_pipe_without_a_count_is_text() {
    let (converted, notes) = convert("en", "Yes|No");

    assert_eq!(converted, "Yes|No");
    assert_eq!(notes.len(), 1);
}

#[test]
fn literal_hashes_are_quoted_inside_plurals() {
    let (converted, _) = convert("en", "#:count item|#:count items");

    assert_eq!(format("en", &converted, &[("count", "3")]), "#3 items");
}

#[test]
fn capitalized_placeholders_are_flagged() {
    let (converted, notes) = convert("en", "Hi :Name");

    assert_eq!(converted, "Hi {Name}");
    assert_eq!(notes.len(), 1);
}

#[test]
fn php_files_are_parsed() {
    let source = r#"<?php

// A comment
return [
    'title' => 'It\'s here',
    "quoted" => "Say \"hi\"\n",
    'nested' => [
        'a' => 'A', /* inline */
        'b' => ['x', 'y'],
    ],
    'old' => array('k' => 'v'),
    7 => 'seven',
];
"#;

    let parsed = parse_php(source).expect("valid file");

    assert_eq!(parsed["title"], "It's here");
    assert_eq!(parsed["quoted"], "Say \"hi\"\n");
    assert_eq!(parsed["nested"]["a"], "A");
    assert_eq!(parsed["nested"]["b"]["1"], "y");
    assert_eq!(parsed["old"]["k"], "v");
    assert_eq!(parsed["7"], "seven");
}

#[test]
fn key_order_follows_the_php_source() {
    let parsed = parse_php("<?php return ['zebra' => 'z', 'apple' => 'a'];").expect("valid file");
    let keys: Vec<_> = parsed.as_object().expect("an object").keys().collect();

    assert_eq!(keys, ["zebra", "apple"]);
}

#[test]
fn unsupported_php_is_an_error_with_a_line_number() {
    for source in [
        "<?php return ['a' => 'x' . 'y'];",
        "<?php return ['a' => \"hello $name\"];",
        "<?php return ['a' => __('x')];",
        "<?php return ['a' => 'unterminated];",
        "<?php echo 1;",
    ] {
        let error = parse_php(source).expect_err(source);

        assert!(!error.is_empty(), "{source}");
    }

    let error = parse_php("<?php\n\nreturn [\n  'a' => 'x' . 'y',\n];").expect_err("concatenation");

    assert!(error.starts_with("line 4:"), "{error}");
}

#[test]
fn whole_files_are_converted_with_paths_in_the_warnings() {
    let source =
        "<?php return ['a' => ['count' => ':count файл|:count файлов'], 'b' => 'Hi :name'];";
    let (converted, warnings) =
        convert_file("ru", "ru/test.php", source, &Options::default()).expect("valid file");

    assert_eq!(converted["b"], "Hi {name}");
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0].file, "ru/test.php");
    assert_eq!(warnings[0].key, "a.count");
}

fn php_directory(name: &str) -> std::path::PathBuf {
    let directory =
        std::env::temp_dir().join(format!("laravel-rust-i18n-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(directory.join("lang/ru")).expect("create the input");
    std::fs::write(
        directory.join("lang/ru/app.php"),
        "<?php return ['hi' => 'Привет :name'];",
    )
    .expect("write app.php");
    std::fs::write(
        directory.join("lang/ru/nav.php"),
        "<?php return ['menu' => 'Меню'];",
    )
    .expect("write nav.php");

    directory
}

#[test]
fn a_locale_can_be_written_as_one_combined_file() {
    let directory = php_directory("combined");
    let options = Options {
        single_file: true,
        ..Options::default()
    };
    let report = convert_directory(&directory.join("lang"), &directory.join("out"), &options)
        .expect("converts");

    assert_eq!(report.written.len(), 1);
    assert!(directory.join("out/ru/_index.json").exists());
    assert!(!directory.join("out/ru/app.json").exists());

    let translator = Translator::load(directory.join("out"));

    assert_eq!(
        translator.trans("ru", "app.hi", &[("name", "Лис")]),
        "Привет Лис"
    );
    assert_eq!(translator.trans("ru", "nav.menu", &[]), "Меню");

    std::fs::remove_dir_all(directory).expect("clean up");
}

#[test]
fn a_combined_file_is_kept_unless_overwrite_is_set() {
    let directory = php_directory("kept");
    let options = Options {
        single_file: true,
        ..Options::default()
    };
    let output = directory.join("out");

    convert_directory(&directory.join("lang"), &output, &options).expect("first run");
    let second = convert_directory(&directory.join("lang"), &output, &options).expect("second run");

    assert!(second.written.is_empty());
    assert_eq!(second.kept.len(), 1);

    std::fs::remove_dir_all(directory).expect("clean up");
}
