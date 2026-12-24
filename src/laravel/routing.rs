//! Locale-aware URLs: language prefixes, domains and query parameters.

use laravel::context;
use laravel::http::{Method, Middleware, Next, Request, Response};
use laravel::lang;
use laravel::prelude::*;

use crate::laravel::locale_routing;

const URL_LOCALE: &str = "laravel_rust_i18n.url_locale";

/// How a request's URL carries the language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocaleUrl {
    /// A path segment in front of every page: `/de/settings`.
    Path,
    /// Hostnames mapped to languages: `[("example.com", "en"), ("de.example.com", "de"),
    /// ("example.hu", "hu")]`, covering subdomains and distinct domains alike. Entries
    /// are `(host, language route)`, matched case-insensitively. The first host for a
    /// language is its canonical host; other hosts for that language redirect to it.
    Domain {
        domains: &'static [(&'static str, &'static str)],
    },
    /// A query parameter such as `?hl=de`.
    Query { parameter: &'static str },
}

/// The languages an application exposes in URLs and how the URL selects one.
///
/// `languages` lists `(url code, catalog locale)` in display order. `aliases` maps older
/// or alternate URL codes to their current code. The fallback is a URL code from
/// `languages`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocaleRouting {
    languages: &'static [(&'static str, &'static str)],
    aliases: &'static [(&'static str, &'static str)],
    strategy: LocaleUrl,
    ignored_segments: &'static [&'static str],
    fallback: &'static str,
    session_key: &'static str,
}

impl Default for LocaleRouting {
    fn default() -> Self {
        Self::new(&[])
    }
}

impl LocaleRouting {
    /// Starts with path-prefix URLs and English as the fallback.
    #[must_use]
    pub const fn new(languages: &'static [(&'static str, &'static str)]) -> Self {
        Self {
            languages,
            aliases: &[],
            strategy: LocaleUrl::Path,
            ignored_segments: &[],
            fallback: "en",
            session_key: "app_locale",
        }
    }

    #[must_use]
    pub const fn with_strategy(mut self, strategy: LocaleUrl) -> Self {
        self.strategy = strategy;
        self
    }

    #[must_use]
    pub const fn path(mut self) -> Self {
        self.strategy = LocaleUrl::Path;
        self
    }

    /// Selects the language by hostname, from an explicit `(host, language route)` map.
    #[must_use]
    pub const fn domains(mut self, domains: &'static [(&'static str, &'static str)]) -> Self {
        self.strategy = LocaleUrl::Domain { domains };
        self
    }

    #[must_use]
    pub const fn query(mut self, parameter: &'static str) -> Self {
        self.strategy = LocaleUrl::Query { parameter };
        self
    }

    #[must_use]
    pub const fn with_aliases(mut self, aliases: &'static [(&'static str, &'static str)]) -> Self {
        self.aliases = aliases;
        self
    }

    /// First path segments served without localization, such as static endpoints,
    /// health checks and API helpers. They are neither redirected nor translated.
    #[must_use]
    pub const fn with_ignored_segments(mut self, segments: &'static [&'static str]) -> Self {
        self.ignored_segments = segments;
        self
    }

    #[must_use]
    pub const fn with_fallback(mut self, route: &'static str) -> Self {
        self.fallback = route;
        self
    }

    #[must_use]
    pub const fn with_session_key(mut self, key: &'static str) -> Self {
        self.session_key = key;
        self
    }

    #[must_use]
    pub const fn languages(&self) -> &'static [(&'static str, &'static str)] {
        self.languages
    }

    #[must_use]
    pub const fn aliases(&self) -> &'static [(&'static str, &'static str)] {
        self.aliases
    }

    #[must_use]
    pub const fn strategy(&self) -> LocaleUrl {
        self.strategy
    }

    #[must_use]
    pub const fn ignored_segments(&self) -> &'static [&'static str] {
        self.ignored_segments
    }

    #[must_use]
    pub const fn fallback(&self) -> &'static str {
        self.fallback
    }

    #[must_use]
    pub const fn session_key(&self) -> &'static str {
        self.session_key
    }

    /// Whether `key` is a current (not aliased) URL code.
    #[must_use]
    pub fn is_language(&self, key: &str) -> bool {
        self.languages.iter().any(|(route, _)| *route == key)
    }

    /// Resolves a URL code, alias or catalog locale to its current URL code.
    #[must_use]
    pub fn canonical_key(&self, input: &str) -> Option<&'static str> {
        if let Some((_, route)) = self.aliases.iter().find(|(alias, _)| *alias == input) {
            return Some(route);
        }
        if let Some((route, _)) = self.languages.iter().find(|(route, _)| *route == input) {
            return Some(route);
        }
        self.key_for_locale(input)
    }

    /// Case-insensitive [`canonical_key`](Self::canonical_key), for hostnames.
    #[must_use]
    pub fn canonical_key_ignore_ascii_case(&self, input: &str) -> Option<&'static str> {
        if let Some((_, route)) = self
            .aliases
            .iter()
            .find(|(alias, _)| alias.eq_ignore_ascii_case(input))
        {
            return Some(route);
        }
        if let Some((route, _)) = self
            .languages
            .iter()
            .find(|(route, _)| route.eq_ignore_ascii_case(input))
        {
            return Some(route);
        }
        self.languages
            .iter()
            .find(|(_, locale)| locale.eq_ignore_ascii_case(input))
            .map(|(route, _)| *route)
    }

    /// The catalog locale a URL code or alias shows.
    #[must_use]
    pub fn locale_for_key(&self, key: &str) -> Option<&'static str> {
        let key = self.canonical_key(key)?;
        self.languages
            .iter()
            .find(|(route, _)| *route == key)
            .map(|(_, locale)| *locale)
    }

    /// The canonical URL code for a catalog locale.
    #[must_use]
    pub fn key_for_locale(&self, locale: &str) -> Option<&'static str> {
        self.languages
            .iter()
            .find(|(_, candidate)| *candidate == locale)
            .map(|(route, _)| *route)
    }

    /// The URL code of the language that best matches an `Accept-Language` header, such as `es-MX,es;q=0.9`.
    ///
    /// Only the languages listed here are considered, so a `lang` file for another one does not hide the visitor's next
    /// choice. A region matches its language (`de-AT` shows `de`) and a language one of its regions (`pt` shows
    /// `pt_BR`).
    #[must_use]
    pub fn preferred_key(&self, accept_language: &str) -> Option<&'static str> {
        let mut tags: Vec<(&str, f32)> = accept_language
            .split(',')
            .filter_map(|part| {
                let mut pieces = part.split(';');
                let tag = pieces.next()?.trim();
                let weight = pieces
                    .find_map(|piece| piece.trim().strip_prefix("q="))
                    .map_or(Ok(1.0), str::parse::<f32>)
                    .ok()?;

                (!tag.is_empty() && weight > 0.0).then_some((tag, weight))
            })
            .collect();
        // Stable, so equal weights keep the order they were sent in
        tags.sort_by(|left, right| right.1.total_cmp(&left.1));

        tags.into_iter().find_map(|(tag, _)| {
            if tag == "*" {
                return Some(self.fallback);
            }

            let tag = normalize(tag);

            broader(&tag).find_map(|tag| {
                self.languages
                    .iter()
                    .find(|(_, locale)| normalize(locale) == tag)
                    .or_else(|| {
                        self.languages.iter().find(|(_, locale)| {
                            broader(&normalize(locale)).any(|locale| locale == tag)
                        })
                    })
                    .map(|(route, _)| *route)
            })
        })
    }

    /// Whether the first path segment is exempt from path-prefix redirects.
    #[must_use]
    pub fn is_ignored(&self, segment: &str) -> bool {
        self.ignored_segments.contains(&segment)
    }

    /// The first host configured for a URL code.
    #[must_use]
    pub fn host_for_key(&self, key: &str) -> Option<&'static str> {
        match self.strategy {
            LocaleUrl::Domain { domains } => domains
                .iter()
                .find(|(_, mapped)| {
                    self.canonical_key(mapped)
                        .is_some_and(|mapped| mapped == key)
                        || mapped.eq_ignore_ascii_case(key)
                })
                .map(|(host, _)| *host),
            _ => None,
        }
    }
}

/// The URL language of the current request, once [`LocalizedRoutes`] has run.
#[must_use]
pub fn url_locale() -> Option<String> {
    context::get_hidden(URL_LOCALE)
}

/// Applies the configured localization strategy to a web route group.
#[derive(Debug, Clone, Copy, Default)]
pub struct LocalizedRoutes;

impl Middleware for LocalizedRoutes {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(routing) = locale_routing() else {
            lang::set_locale(request.preferred_locale());
            return Ok(next.run(request).await);
        };

        if routing.is_ignored(first_segment(request.path())) {
            return Ok(next.run(request).await);
        }

        let decision = match routing.strategy() {
            LocaleUrl::Path => path_decision(&request, routing),
            LocaleUrl::Domain { domains } => domain_decision(&request, routing, domains),
            LocaleUrl::Query { parameter } => query_decision(&request, routing, parameter),
        };

        match decision {
            Decision::Continue => Ok(next.run(request).await),
            Decision::Redirect(target) => Ok(Redirect::to(target).into_response()),
        }
    }
}

enum Decision {
    Continue,
    Redirect(String),
}

fn path_decision(request: &Request, routing: LocaleRouting) -> Decision {
    let path = request.path();
    let first = first_segment(path);

    if is_localized_path(path) {
        let canonical = routing.canonical_key(first);
        let target = canonical.unwrap_or(routing.fallback());
        if canonical == Some(first) {
            set_request_locale(request, routing, target);
            return Decision::Continue;
        }

        set_request_locale(request, routing, target);
        if request.method() != Method::GET {
            return Decision::Continue;
        }

        let rest = path_rest(path, first);
        return Decision::Redirect(format!("/{target}{rest}{}", query_suffix(request)));
    }

    let key = detected_key(request, routing);
    if request.method() != Method::GET {
        // Forms post to the unlocalized URL and name the language of their page in
        // `Accept-Language`, so validation answers in that language rather than a
        // remembered one.
        set_request_locale(
            request,
            routing,
            browser_key(request, routing).unwrap_or(key),
        );
        return Decision::Continue;
    }

    set_request_locale(request, routing, key);
    let target = if path == "/" {
        format!("/{key}")
    } else {
        format!("/{key}{path}")
    };
    Decision::Redirect(format!("{target}{}", query_suffix(request)))
}

fn domain_decision(
    request: &Request,
    routing: LocaleRouting,
    domains: &'static [(&'static str, &'static str)],
) -> Decision {
    let host = request.host().trim_end_matches('.').to_ascii_lowercase();
    let Some((_, mapped)) = domains
        .iter()
        .find(|(candidate, _)| candidate.trim_end_matches('.').eq_ignore_ascii_case(&host))
    else {
        apply_detected_locale(request, routing);
        return Decision::Continue;
    };

    let Some(key) = routing.canonical_key(mapped) else {
        apply_detected_locale(request, routing);
        return Decision::Continue;
    };

    let canonical_host = routing.host_for_key(key).unwrap_or(mapped);
    if request.method() != Method::GET || host.eq_ignore_ascii_case(canonical_host) {
        set_request_locale(request, routing, key);
        return Decision::Continue;
    }

    let scheme = request
        .origin()
        .split_once("://")
        .map(|(scheme, _)| scheme.to_owned())
        .unwrap_or_else(|| "http".to_owned());
    Decision::Redirect(format!(
        "{scheme}://{canonical_host}{}{}",
        request.path(),
        query_suffix(request)
    ))
}

fn query_decision(request: &Request, routing: LocaleRouting, parameter: &'static str) -> Decision {
    let value = request
        .uri()
        .query()
        .and_then(|query| query_value(query, parameter));

    if let Some(value) = value
        && let Some(key) = routing.canonical_key(&value)
    {
        if key != value {
            set_request_locale(request, routing, key);
            if request.method() != Method::GET {
                return Decision::Continue;
            }
            return Decision::Redirect(request.full_url_with_query([(parameter, key)]));
        }
        set_request_locale(request, routing, key);
        return Decision::Continue;
    }

    apply_detected_locale(request, routing);
    Decision::Continue
}

fn apply_detected_locale(request: &Request, routing: LocaleRouting) {
    let key = if request.method() == Method::GET {
        detected_key(request, routing)
    } else {
        browser_key(request, routing).unwrap_or_else(|| detected_key(request, routing))
    };
    set_request_locale(request, routing, key);
}

fn set_request_locale(request: &Request, routing: LocaleRouting, key: &'static str) {
    let locale = routing.locale_for_key(key).unwrap_or(key);
    lang::set_locale(locale);
    context::add_hidden(URL_LOCALE, key);

    if let Ok(session) = request.session()
        && session.get::<String>(routing.session_key()).as_deref() != Some(locale)
    {
        session.put(routing.session_key(), locale);
    }
}

fn detected_key(request: &Request, routing: LocaleRouting) -> &'static str {
    if let Some(value) = request
        .session()
        .ok()
        .and_then(|session| session.get::<String>(routing.session_key()))
        .filter(|value| !value.is_empty())
    {
        return routing.canonical_key(&value).unwrap_or(routing.fallback());
    }

    browser_key(request, routing).unwrap_or(routing.fallback())
}

fn browser_key(request: &Request, routing: LocaleRouting) -> Option<&'static str> {
    routing.preferred_key(request.header("accept-language")?)
}

fn normalize(locale: &str) -> String {
    locale.replace('-', "_").to_lowercase()
}

/// The locale, and then without each of its last parts: `zh_hant_tw`, `zh_hant`, and `zh`.
fn broader(locale: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(locale), |locale| {
        locale.rfind('_').map(|end| &locale[..end])
    })
}

fn first_segment(path: &str) -> &str {
    path.trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or_default()
}

/// The PHP language detector's test for `/{language}` paths: a two-letter language,
/// optionally with a region, followed by the end of the path or a slash. A longer path
/// segment such as `/app` or `/login` does not count as a language.
fn is_localized_path(path: &str) -> bool {
    let bytes = path.trim_start_matches('/').as_bytes();
    if bytes.len() < 2 || !bytes[0].is_ascii_lowercase() || !bytes[1].is_ascii_lowercase() {
        return false;
    }

    match bytes.get(2) {
        None | Some(b'/') => true,
        Some(b'-' | b'_') => {
            let mut index = 3;
            while index < bytes.len() && bytes[index].is_ascii_alphanumeric() {
                index += 1;
            }
            index - 3 >= 2 && (index == bytes.len() || bytes[index] == b'/')
        }
        _ => false,
    }
}

fn path_rest<'a>(path: &'a str, segment: &str) -> &'a str {
    path.trim_start_matches('/')
        .strip_prefix(segment)
        .unwrap_or_default()
}

fn query_suffix(request: &Request) -> String {
    request
        .uri()
        .query()
        .filter(|query| !query.is_empty())
        .map(|query| format!("?{query}"))
        .unwrap_or_default()
}

fn query_value(query: &str, name: &str) -> Option<String> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .find_map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decode(key) == name).then(|| decode(value))
        })
        .filter(|value| !value.is_empty())
}

fn decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        match bytes[index] {
            b'+' => output.push(b' '),
            b'%' if index + 2 < bytes.len() => {
                let hex = |byte: u8| match byte {
                    b'0'..=b'9' => Some(byte - b'0'),
                    b'a'..=b'f' => Some(byte - b'a' + 10),
                    b'A'..=b'F' => Some(byte - b'A' + 10),
                    _ => None,
                };
                match (hex(bytes[index + 1]), hex(bytes[index + 2])) {
                    (Some(high), Some(low)) => {
                        output.push(high << 4 | low);
                        index += 3;
                        continue;
                    }
                    _ => output.push(bytes[index]),
                }
            }
            byte => output.push(byte),
        }
        index += 1;
    }

    String::from_utf8_lossy(&output).into_owned()
}

#[cfg(test)]
mod tests {
    use super::{LocaleRouting, is_localized_path, query_value};

    const LANGUAGES: &[(&str, &str)] = &[("en", "en"), ("pt-BR", "pt_BR"), ("zh", "zh_CN")];
    const ALIASES: &[(&str, &str)] = &[("zh-CN", "zh"), ("pt_BR", "pt-BR")];

    #[test]
    fn localized_paths_need_a_language_segment() {
        assert!(is_localized_path("/en"));
        assert!(is_localized_path("/pt-BR/settings"));
        assert!(is_localized_path("/xx/legal"));
        assert!(is_localized_path("/zh_CN"));
        assert!(!is_localized_path("/app"));
        assert!(!is_localized_path("/login"));
        assert!(!is_localized_path("/klingon/legal"));
        assert!(!is_localized_path("/a/b"));
    }

    #[test]
    fn url_codes_aliases_and_catalog_locales_resolve() {
        let routing = LocaleRouting::new(LANGUAGES).with_aliases(ALIASES);

        assert_eq!(routing.canonical_key("zh-CN"), Some("zh"));
        assert_eq!(routing.canonical_key("zh_CN"), Some("zh"));
        assert_eq!(routing.canonical_key("zh"), Some("zh"));
        assert_eq!(routing.canonical_key("pt_BR"), Some("pt-BR"));
        assert_eq!(routing.canonical_key("pt-br"), None);
        assert_eq!(
            routing.canonical_key_ignore_ascii_case("pt-br"),
            Some("pt-BR")
        );
        assert_eq!(routing.locale_for_key("zh"), Some("zh_CN"));
        assert_eq!(routing.key_for_locale("pt_BR"), Some("pt-BR"));
    }

    #[test]
    fn a_browser_gets_the_first_language_offered() {
        let routing = LocaleRouting::new(LANGUAGES);

        for (header, key) in [
            ("tlh, pt-BR;q=0.8, en;q=0.9", Some("en")),
            ("tlh,zh-Hant-TW", Some("zh")),
            ("pt", Some("pt-BR")),
            ("PT_br", Some("pt-BR")),
            ("tlh;q=1, *;q=0.1", Some("en")),
            ("de, pt;q=0", None),
            ("de;q=nonsense", None),
            ("", None),
        ] {
            assert_eq!(routing.preferred_key(header), key, "{header}");
        }
    }

    #[test]
    fn query_values_are_percent_decoded() {
        assert_eq!(
            query_value("hl=pt%2DBR&x=1", "hl").as_deref(),
            Some("pt-BR")
        );
        assert_eq!(query_value("x=1&hl=de", "hl").as_deref(), Some("de"));
        assert_eq!(query_value("hl=", "hl"), None);
    }
}
