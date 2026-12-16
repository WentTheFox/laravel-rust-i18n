#![cfg(feature = "laravel")]

use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_rust_i18n::laravel::{
    __, I18nServiceProvider, SetLocale, locale, set_locale, trans_choice,
};

#[laravel::input]
#[validate(anyone)]
pub struct SignUp {
    #[validate(required, email)]
    email: String,
    #[validate(required, min_length(3))]
    name: String,
}

async fn sign_up(Valid(_form): Valid<SignUp>) -> &'static str {
    "welcome"
}

async fn taken() -> laravel::Result<&'static str> {
    laravel::validation::invalid!(email => "This email address is already taken.");
}

async fn greet() -> String {
    format!(
        "{} | {} | {}",
        locale(),
        __("app.greeting", &[("name", "Fox")]),
        trans_choice("app.files", 3, &[])
    )
}

async fn shared() -> Json<serde_json::Value> {
    set_locale("de");

    Json(laravel_rust_i18n::laravel::namespaces(&["*"]))
}

async fn forced() -> String {
    set_locale("de");

    __("Save", &[])
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/app"))
        .with_providers(|providers| {
            providers.add(
                I18nServiceProvider::new()
                    .with_package("billing", &[("en", "invoice", r#"{ "paid": "Paid" }"#)]),
            );
        })
        .with_middleware(|middleware, _| {
            middleware.api(|api| {
                api.append(SetLocale);
            });
        })
        .with_routing(|routing, _| {
            routing
                .api(|route| {
                    route.get("/greet", greet);
                    route.get("/forced", forced);
                    route.get("/shared", shared);
                    route.post("/sign-up", sign_up);
                    route.post("/taken", taken);
                })
                .web(|route| {
                    route.get("/plain", greet);
                    route.get("/package", async || __("billing::invoice.paid", &[]));
                    route.get("/view", async || {
                        laravel::view::view("translated", laravel::view::data! {})
                    });
                });
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_locale_is_english_until_something_sets_it(app: Application) {
    app.get("/plain")
        .await
        .assert_ok()
        .assert_see("en | Hello Fox | 3 files");
}

#[laravel::test]
async fn app_locale_is_the_locale_until_something_sets_it() {
    let app = configure().with_env("APP_LOCALE", "de").create();

    app.get("/plain")
        .await
        .assert_ok()
        .assert_see("de | Hallo Fox | 3 Dateien");
}

#[laravel::test(app = create)]
async fn the_middleware_follows_the_browser(app: Application) {
    app.get("/api/greet")
        .header("accept-language", "de-DE,de;q=0.9")
        .await
        .assert_ok()
        .assert_see("de | Hallo Fox | 3 Dateien");
    app.get("/api/greet")
        .await
        .assert_ok()
        .assert_see("en | Hello Fox");
}

#[laravel::test(app = create)]
async fn code_can_set_the_locale(app: Application) {
    app.get("/api/forced")
        .await
        .assert_ok()
        .assert_see("Speichern");
}

#[laravel::test(app = create)]
async fn namespaces_are_shared_in_the_current_locale(app: Application) {
    app.get("/api/shared")
        .await
        .assert_ok()
        .assert_see("Speichern");
}

#[laravel::test(app = create)]
async fn package_translations_are_registered(app: Application) {
    app.get("/package").await.assert_ok().assert_see("Paid");
}

#[laravel::test(app = create)]
async fn validation_messages_are_in_the_requests_locale(app: Application) {
    app.post("/api/sign-up")
        .header("accept-language", "de")
        .json(json!({ "email": "nope", "name": "ab" }))
        .await
        .assert_status(422)
        .assert_json(json!({
            "message": "E-Mail-Adresse muss eine gültige E-Mail-Adresse sein. (und 1 weiterer Fehler)",
            "errors": {
                "email": ["E-Mail-Adresse muss eine gültige E-Mail-Adresse sein."],
                "name": ["name braucht mindestens 3 Zeichen."],
            },
        }));
}

#[laravel::test(app = create)]
async fn validation_plurals_follow_the_locales_rules(app: Application) {
    app.post("/api/sign-up")
        .header("accept-language", "ru")
        .json(json!({ "email": "fox@example.com", "name": "ab" }))
        .await
        .assert_status(422)
        .assert_json(json!({
            "message": "Поле name должно содержать не менее 3 символов.",
            "errors": { "name": ["Поле name должно содержать не менее 3 символов."] },
        }));
}

#[laravel::test(app = create)]
async fn validation_without_translations_is_left_to_the_framework(app: Application) {
    app.post("/api/sign-up")
        .json(json!({ "email": "nope", "name": "Fox" }))
        .await
        .assert_status(422)
        .assert_json(json!({
            "message": "The email field must be a valid email address.",
            "errors": { "email": ["The email field must be a valid email address."] },
        }));
}

#[laravel::test(app = create)]
async fn custom_messages_are_translated_as_whole_strings(app: Application) {
    app.post("/api/taken")
        .header("accept-language", "de")
        .await
        .assert_status(422)
        .assert_json(json!({
            "message": "Diese E-Mail-Adresse ist schon vergeben.",
            "errors": { "email": ["Diese E-Mail-Adresse ist schon vergeben."] },
        }));
}

#[cfg(feature = "minijinja")]
#[laravel::test]
async fn templates_translate() {
    let app = configure().with_env("APP_LOCALE", "de").create();

    app.get("/view")
        .await
        .assert_ok()
        .assert_see("de: Hallo Fuchs, 1 Datei, Speichern");
}

static LOCALE_IN_THE_JOB: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

#[derive(laravel::queue::Queueable)]
struct RecordLocale;

#[laravel::queue::job]
impl RecordLocale {
    async fn handle(self) {
        *LOCALE_IN_THE_JOB.lock().unwrap() = Some(__("Save", &[]));
    }
}

#[tokio::test]
async fn a_job_runs_in_the_locale_it_was_dispatched_in() {
    let app = configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/dispatch", async || -> laravel::Result<&'static str> {
                    set_locale("de");
                    RecordLocale.dispatch().await?;

                    Ok("dispatched")
                });
            });
        })
        .create();

    app.get("/dispatch").await.assert_ok();

    assert_eq!(
        LOCALE_IN_THE_JOB.lock().unwrap().as_deref(),
        Some("Speichern")
    );
}

#[laravel::test(app = create)]
async fn an_untranslated_rule_does_not_borrow_the_message_of_a_looser_one(app: Application) {
    app.post("/api/sign-up")
        .header("accept-language", "fr")
        .json(json!({ "email": "fox@example.com", "name": "ab" }))
        .await
        .assert_status(422)
        .assert_json(json!({
            "message": "The name field must be at least 3 characters.",
            "errors": { "name": ["The name field must be at least 3 characters."] },
        }));
}
