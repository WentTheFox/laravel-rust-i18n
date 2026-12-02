# laravel-rust-i18n

[![crates.io](https://img.shields.io/crates/v/laravel-rust-i18n?logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-i18n)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-i18n?logo=docs.rs&label=docs.rs)](https://docs.rs/laravel-rust-i18n)
[![npm](https://img.shields.io/npm/v/%40went.tf%2Flaravel-rust-i18n?logo=npm&label=npm)](https://www.npmjs.com/package/@went.tf/laravel-rust-i18n)
[![CI](https://img.shields.io/github/actions/workflow/status/WentTheFox/laravel-rust-i18n/ci.yml?branch=main&label=CI)](https://github.com/WentTheFox/laravel-rust-i18n/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/crates/msrv/laravel-rust-i18n?label=MSRV)](https://crates.io/crates/laravel-rust-i18n)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-i18n)](LICENSE)

ICU MessageFormat localization for [Laravel for Rust](https://laravel.com/rust) applications, in two halves that share one
file format:

- **[`laravel-rust-i18n`](https://crates.io/crates/laravel-rust-i18n)** (Rust crate): loads `lang/<locale>/<namespace>.json` (or all of a locale's namespaces from one `lang/<locale>/_index.json`), picks a locale from `Accept-Language`,
  translates keys with CLDR plural rules, and shares whole namespaces with the frontend. It also ships a
  converter for Laravel PHP language files. It does not depend on the framework unless you turn on the `laravel` feature, so
  it works in any Axum app.
- **[`@went.tf/laravel-rust-i18n`](https://www.npmjs.com/package/@went.tf/laravel-rust-i18n)** (npm package): formats the shared messages in the browser, with rich-text tags, a Vue
  `<Trans>` component and an Inertia adapter.

Messages are [ICU MessageFormat](https://unicode-org.github.io/icu/userguide/format_parse/messages/), so plurals follow each
language's own rules instead of a `one|many` convention:

```json
{
    "greeting": "Hello {name}",
    "files": "{count, plural, =0 {No files} one {# file} other {# files}}",
    "terms": "Read the <t1>terms</t1> first"
}
```

## Rust

```rust
use laravel_rust_i18n::Translator;

let translator = Translator::load("lang");

let locale = translator.resolve_locale(Some("pt-BR,pt;q=0.9,en;q=0.5")); // "pt_BR" if lang/pt_BR exists
let text = translator.trans(locale, "profile.files", &[("count", "3")]);
```

- Keys are `namespace.path.to.message`: `profile.apiKeys.none` is `apiKeys.none` in `lang/<locale>/profile.json`, or `profile` → `apiKeys` → `none` in `lang/<locale>/_index.json`.
- A locale may keep everything in one `_index.json` (its top-level keys are the namespaces), in separate files, or both; a namespace
  that also has its own file is taken from that file. `laravel-rust-i18n convert --single-file` writes the combined layout.
- A locale falls back to English (change it with `with_default_locale`) for any message it lacks, and a missing key
  returns the key itself.
- `resolve_locale` honours `q` weights, ignores case, and tries `pt-BR` as `pt_BR` before `pt`.
- `namespaces(locale, &["profile"])` returns the merged catalogs as JSON, ready to put in an Inertia prop.
- The server formats `{name}`, `{n, plural, …}`, `#` and `'` quoting. Anything else is returned as written, so a bad
  translation is visible instead of fatal. Tags and number or date formatting are the frontend's job.

With the `laravel` feature, `laravel_rust_i18n::laravel::translator()` is a process-wide translator rooted at
`<base path>/lang`.

### Sharing translations with Inertia

```rust
let locale = translator.resolve_locale(request.header("accept-language"));

props! {
    "locale" => locale,
    "translations" => translator.namespaces(locale, &["global", "profile"]),
}
```

## Frontend

```ts
import { useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue'; // or /inertia/react

const { t } = useTranslation();
t('profile.files', { count: 3 });
```

In Vue, `app.use(i18nPlugin)` also adds `$t(key, values)` to every template, for components that translate a lot and do not
want a `useTranslation()` call each (`i18nPlugin` comes from the same module as `useTranslation`, and from `createI18n`):

```ts
import { i18nPlugin } from '@went.tf/laravel-rust-i18n/inertia/vue';

createInertiaApp({ setup: ({ el, App, props, plugin }) => createApp({ render: () => h(App, props) }).use(plugin).use(i18nPlugin).mount(el) });
```

Rich text, in Vue (named slots) and in React (a render function per tag):

```vue
<script setup>
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';
</script>

<template>
    <Trans i18n-key="profile.terms">
        <template #t1="{ text }"><a href="/terms">{{ text }}</a></template>
    </Trans>
</template>
```

```tsx
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/react';

<Trans i18nKey="profile.terms" tags={{ t1: ({ text }) => <a href="/terms">{text}</a> }} />;
```

Tag names must start with a letter (FormatJS rejects numeric ones), so tags are `<t0>`, `<t1>`, …. A tag without a slot (Vue) or
render function (React) renders its text; a render function also receives the nested content as `children`.
`createI18n` in `@went.tf/laravel-rust-i18n/vue` and `/react` builds the same pair around any source of
`{ locale, translations }` (for a router other than Inertia), and `formatText`, `formatRich` and `createTranslator` from the
package root work without a framework. The package ships its own TypeScript definitions, is ESM only, and is tested on Node 24.x and 26.x.

### Typed keys

Opt in to keys that are checked at build time by declaring the catalog the app ships, usually its English one:

```ts
// resources/js/i18n.d.ts
import type en from '../../lang/en/_index.json';

declare module '@went.tf/laravel-rust-i18n' {
    interface Register {
        translations: typeof en;
    }
}
```

`t`, `message`, `<Trans>` and `$t` then accept only dot paths that exist in that catalog, so a typo or a removed key fails
`tsc` / `vue-tsc`. With one file per namespace, register the namespaces side by side, which is the shape `_index.json` has:

```ts
import type global from '../../lang/en/global.json';
import type profile from '../../lang/en/profile.json';

declare module '@went.tf/laravel-rust-i18n' {
    interface Register {
        translations: { global: typeof global; profile: typeof profile };
    }
}
```

Without a `Register`, keys are plain strings. Only keys are checked, not the `{values}` a message expects, and a key built at
runtime needs a cast or a template-literal type. Enable `resolveJsonModule` in the app's `tsconfig.json`.

Catch broken translations in CI instead of in production:

```ts
import { findInvalidMessages } from '@went.tf/laravel-rust-i18n';

expect(findInvalidMessages('ru', JSON.parse(readFileSync('lang/ru/profile.json', 'utf8')))).toEqual([]);
```

## Converting Laravel language files

```sh
cargo install laravel-rust-i18n
laravel-rust-i18n convert lang lang-json --skip validation,auth,passwords,pagination
```

Converts `lang/<locale>/<file>.php` to `<locale>/<file>.json`, keeping the key order:

| Laravel | ICU |
| --- | --- |
| `Hello :name` | `Hello {name}` |
| `:count day\|:count days` | `{count, plural, one {# day} other {# days}}` |
| `{0} none\|{1} one\|[2,*] :count many` | `{count, plural, =0 {none} =1 {one} other {# many}}` |
| `<0>link</0>`, `<0/>` | `<t0>link</t0>`, `<t0></t0>` |
| literal `{`, `}` | quoted (`'{'`) |

Languages with three or more plural forms (Russian, Polish, Arabic…) use a per-language rule in Laravel; the converter maps
each form to the CLDR category it corresponds to, using the rules of `MessageSelector::getPluralIndex`. It prints a warning
for everything it could not convert faithfully, and exits with status 1 under `--strict`:

- a language needs plural categories that the translation's forms do not cover (a Hebrew message with no dual form),
- more forms than it has a mapping for (Welsh),
- tags that do not pair up, which is a typo in the translation and would not render,
- `:Name`, which capitalizes in Laravel and cannot in ICU.

Existing JSON files are kept unless you pass `--overwrite`. Only literal PHP arrays are read (strings, nested arrays,
integer keys); concatenation, variables and function calls are reported with the line number.

## Crowdin

The JSON files can be uploaded as-is. Point the config at them with `preserve_hierarchy: true`:

```yaml
files:
    - source: /lang/en/*.json
      translation: /lang/%two_letters_code%/%original_file_name%
```

Underscored codes (`pt_BR`) need a language mapping, because Crowdin's `%two_letters_code%` drops the region.

## Contributing

Commits follow [Conventional Commits](https://www.conventionalcommits.org), because releases are made from them. The repository
squash-merges, so the **pull request title** is what counts and is linted:

| Title | Effect on the next release |
| --- | --- |
| `fix: keep tag order in converted messages` | patch |
| `feat(convert): map Welsh plural forms` | minor |
| `feat!: rename Translator::load` (or a `BREAKING CHANGE:` footer) | minor while below 1.0, major after |
| `docs:`, `test:`, `refactor:`, `ci:`, `chore:`, `build:`, `perf:` | none on their own |

To lint your own commit messages locally, run `pnpm install` once and `git config core.hooksPath .githooks`.

## Releasing

Releases are made from `main` and need no manual version bump:

1. [release-please](https://github.com/googleapis/release-please) keeps a release pull request open that bumps `Cargo.toml`,
   `Cargo.lock` and `js/package.json` to one shared version and writes `CHANGELOG.md`.
2. Merging it tags `vX.Y.Z` and creates the GitHub release.
3. The same workflow run then publishes the crate and the npm package, through trusted publishing and only if that version is
   not on the registry yet.

## Licence

MIT
