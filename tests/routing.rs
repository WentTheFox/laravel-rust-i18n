#![cfg(feature = "laravel")]

use laravel::foundation::Application;
use laravel::lang;
use laravel::testing::prelude::*;
use laravel_rust_i18n::laravel::{
    I18nServiceProvider, LocaleRouting, LocaleUrl, LocalizedRoutes, url_locale,
};

const LANGUAGES: &[(&str, &str)] = &[
    ("en", "en"),
    ("de", "de"),
    ("hu", "hu"),
    ("ru", "ru"),
    ("pt-BR", "pt_BR"),
    ("zh", "zh_CN"),
];
const ALIASES: &[(&str, &str)] = &[("pt_BR", "pt-BR"), ("zh_CN", "zh"), ("zh-CN", "zh")];
const IGNORED: &[&str] = &["frontend", "status"];

async fn info() -> String {
    format!(
        "{}|{}|{}",
        lang::locale(),
        url_locale().unwrap_or_default(),
        lang::get!("Save")
    )
}

fn application(routing: LocaleRouting) -> Application {
    Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/app"))
        .with_providers(move |providers| {
            providers.add(I18nServiceProvider::new().with_locale_routing(routing));
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(LocalizedRoutes);
            });
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", info);
                route.get("/plain", info);
                route.post("/plain", info);
                route.get("/ignored/thing", info);
                route.get("/frontend/{rest}", info);
                route.get("/{language}", info);
                route.get("/{language}/plain", info);
            });
        })
        .create()
}

fn paths() -> Application {
    application(
        LocaleRouting::new(LANGUAGES)
            .with_aliases(ALIASES)
            .with_ignored_segments(IGNORED)
            .with_fallback("en"),
    )
}

fn domains() -> Application {
    application(
        LocaleRouting::new(&LANGUAGES[..3])
            .domains(&[
                ("example.com", "en"),
                ("de.example.com", "de"),
                ("example.hu", "hu"),
                ("old.example.com", "de"),
            ])
            .with_ignored_segments(IGNORED),
    )
}

fn query() -> Application {
    application(
        LocaleRouting::new(LANGUAGES)
            .query("hl")
            .with_aliases(ALIASES)
            .with_ignored_segments(IGNORED)
            .with_fallback("en"),
    )
}

#[laravel::test(app = paths)]
async fn a_path_without_a_language_goes_to_the_browsers_language(app: Application) {
    app.get("/plain")
        .header("accept-language", "ru")
        .await
        .assert_redirect_to("/ru/plain");
    app.get("/plain")
        .header("accept-language", "tlh")
        .await
        .assert_redirect_to("/en/plain");
    app.get("/")
        .header("accept-language", "de")
        .await
        .assert_redirect_to("/de");
}

#[laravel::test(app = paths)]
async fn a_localized_path_sets_the_catalog_locale(app: Application) {
    app.get("/pt-BR/plain")
        .await
        .assert_ok()
        .assert_see("pt_BR|pt-BR|Save");
}

#[laravel::test(app = paths)]
async fn an_outdated_or_unknown_language_redirects(app: Application) {
    app.get("/pt_BR/plain?x=1")
        .await
        .assert_redirect_to("/pt-BR/plain?x=1");
    app.get("/zh-CN").await.assert_redirect_to("/zh");
    app.get("/xx/plain").await.assert_redirect_to("/en/plain");
}

#[laravel::test(app = paths)]
async fn an_ignored_path_is_not_redirected_or_translated(app: Application) {
    app.get("/frontend/thing")
        .header("accept-language", "de")
        .await
        .assert_ok()
        .assert_see("en||Save");
    app.get("/ignored/thing")
        .header("accept-language", "de")
        .await
        .assert_redirect_to("/de/ignored/thing");
}

#[laravel::test(app = paths)]
async fn a_form_post_uses_the_language_it_sends(app: Application) {
    let remembered = app.get("/de/plain").await;
    remembered.assert_ok();

    app.post("/plain")
        .with_cookies_from(&remembered)
        .header("accept-language", "ru")
        .await
        .assert_ok()
        .assert_see("ru|ru|Save");
}

#[laravel::test(app = paths)]
async fn the_remembered_language_wins(app: Application) {
    let first = app.get("/de/plain").await;
    first.assert_ok();

    app.get("/plain")
        .with_cookies_from(&first)
        .header("accept-language", "ru")
        .await
        .assert_redirect_to("/de/plain");
}

#[laravel::test(app = paths)]
async fn a_page_keeps_its_query_string_when_redirected(app: Application) {
    app.get("/plain?x=1")
        .header("accept-language", "de")
        .await
        .assert_redirect_to("/de/plain?x=1");
}

#[laravel::test(app = domains)]
async fn a_domain_picks_its_language(app: Application) {
    app.get("/plain")
        .header("host", "de.example.com")
        .await
        .assert_ok()
        .assert_see("de|de|Speichern");
    app.get("/plain")
        .header("host", "example.hu")
        .await
        .assert_ok();
}

#[laravel::test(app = domains)]
async fn another_domain_for_the_same_language_redirects_to_the_first(app: Application) {
    app.get("/plain?x=1")
        .header("host", "old.example.com")
        .await
        .assert_redirect_to("http://de.example.com/plain?x=1");
}

#[laravel::test(app = domains)]
async fn a_host_is_matched_without_case_or_a_trailing_dot(app: Application) {
    app.get("/plain")
        .header("host", "DE.Example.Com.")
        .await
        .assert_ok()
        .assert_see("de|de|Speichern");
}

#[laravel::test(app = domains)]
async fn an_alias_domain_does_not_redirect_a_write(app: Application) {
    app.post("/plain")
        .header("host", "old.example.com")
        .await
        .assert_ok()
        .assert_see("de|de|Speichern");
}

#[laravel::test(app = domains)]
async fn an_unconfigured_domain_falls_back_without_redirecting(app: Application) {
    app.get("/plain")
        .header("host", "service.internal")
        .header("accept-language", "de")
        .await
        .assert_ok()
        .assert_see("de|de|Speichern");
}

#[laravel::test(app = query)]
async fn a_query_parameter_selects_the_language(app: Application) {
    app.get("/plain?hl=de")
        .await
        .assert_ok()
        .assert_see("de|de|Speichern");
    app.get("/plain?hl=de")
        .header("accept-language", "ru")
        .await
        .assert_ok()
        .assert_see("de|de|Speichern");
}

#[laravel::test(app = query)]
async fn a_query_language_is_remembered(app: Application) {
    let first = app.get("/plain?hl=hu").await;
    first.assert_ok();

    app.get("/plain")
        .with_cookies_from(&first)
        .header("accept-language", "de")
        .await
        .assert_ok()
        .assert_see("hu|hu|Save");
}

#[laravel::test(app = domains)]
async fn a_domain_strategy_also_skips_ignored_segments(app: Application) {
    app.get("/frontend/thing")
        .header("host", "de.example.com")
        .await
        .assert_ok()
        .assert_see("en||Save");
    app.get("/frontend/thing")
        .header("host", "old.example.com")
        .await
        .assert_ok()
        .assert_see("en||Save");
}

#[laravel::test(app = query)]
async fn a_query_strategy_skips_ignored_segments(app: Application) {
    app.get("/frontend/thing?hl=de")
        .await
        .assert_ok()
        .assert_see("en||Save");
    app.get("/frontend/thing?hl=pt_BR")
        .await
        .assert_ok()
        .assert_see("en||Save");
}

#[laravel::test(app = query)]
async fn an_outdated_query_language_redirects_to_the_current_one(app: Application) {
    app.get("/plain?x=1&hl=pt_BR&y=2")
        .await
        .assert_redirect_to("/plain?x=1&y=2&hl=pt-BR");
}

#[laravel::test(app = query)]
async fn a_write_with_an_outdated_query_language_is_not_redirected(app: Application) {
    app.post("/plain?hl=pt_BR")
        .await
        .assert_ok()
        .assert_see("pt_BR|pt-BR|Save");
}

#[laravel::test(app = query)]
async fn an_unknown_query_language_uses_the_browser(app: Application) {
    app.get("/plain?hl=nonsense")
        .header("accept-language", "de")
        .await
        .assert_ok()
        .assert_see("de|de|Speichern");
}

#[laravel::test(app = query)]
async fn a_query_strategy_follows_the_browser_without_a_parameter(app: Application) {
    app.get("/plain")
        .header("accept-language", "de")
        .await
        .assert_ok()
        .assert_see("de|de|Speichern");
}

#[laravel::test]
async fn the_strategy_can_be_chosen_after_the_languages() {
    let routing =
        LocaleRouting::new(LANGUAGES).with_strategy(LocaleUrl::Query { parameter: "lang" });
    assert_eq!(routing.strategy(), LocaleUrl::Query { parameter: "lang" });
    assert_eq!(routing.canonical_key("pt_BR"), Some("pt-BR"));
}
