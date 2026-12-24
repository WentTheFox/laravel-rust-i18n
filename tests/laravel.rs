#![cfg(feature = "laravel")]

use laravel::lang;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_rust_i18n::laravel::{I18nServiceProvider, get_in, translations};

fn create() -> Application {
    Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/app"))
        .with_providers(|providers| {
            providers.add(I18nServiceProvider::new());
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/shared", async || {
                    lang::set_locale("de");

                    Json(translations(&["*"]))
                });
                route.get("/in", async || {
                    format!("{}|{}", get_in("de", "Save"), get_in("de", "Missing"))
                });
            });
        })
        .create()
}

#[laravel::test(app = create)]
async fn translations_are_shared_in_the_frameworks_locale(app: Application) {
    app.get("/shared")
        .await
        .assert_ok()
        .assert_json(serde_json::json!({ "Save": "Speichern" }));
}

#[laravel::test(app = create)]
async fn a_message_is_read_in_another_language(app: Application) {
    app.get("/in")
        .await
        .assert_ok()
        .assert_see("Speichern|Missing");
}
