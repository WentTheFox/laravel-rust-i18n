# @went.tf/laravel-rust-i18n

The frontend half of [laravel-rust-i18n](https://github.com/WentTheFox/laravel-rust-i18n): it formats the messages a
[Laravel for Rust](https://laravel.com/rust/docs/localization) app shares as Inertia props, the way the server formats them.

```sh
pnpm add @went.tf/laravel-rust-i18n
```

## Usage

```ts
import { useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue'; // or /inertia/react

const { t, transChoice } = useTranslation();
t('nav.greeting', { name: 'Fox' }); // "Welcome back, :name!" → "Welcome back, Fox!"
transChoice('profile.files', 3); // { "one": ":count file", "other": ":count files" } → "3 files"
```

The server shares `locale` and `translations`, the flat messages of
[`translations(&[...])`](https://github.com/WentTheFox/laravel-rust-i18n#sharing-translations-with-inertia). `__` and `trans`
are the same as `t`. A key without a message is formatted as the message itself.

Messages use the framework's format:

- `:name`, `:Name` (capitalizes the value) and `:NAME` (all capitals) placeholders,
- plurals as objects keyed by CLDR category or exact number (`=0`), picked by `count` with `Intl.PluralRules`; `other` is
  the default. `transChoice(key, 1204, { count: '1,204' })` writes the number your way.

In Vue, `app.use(i18nPlugin)` also adds `$t(key, values)` and `$tChoice(key, count, values)` to every template
(`i18nPlugin` comes from the same module as `useTranslation`, and from `createI18n`):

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

A tag without a slot (Vue) or render function (React) renders its text; a render function also receives the nested content as
`children`. A message whose tags do not pair up is shown as written. `createI18n` in `@went.tf/laravel-rust-i18n/vue` and
`/react` builds the same pair around any source of `{ locale, translations }`, and `formatText`, `formatRich` and
`createTranslator` from the package root work without a framework. The package has no dependencies, ships its own TypeScript
definitions, is ESM only, and is tested on Node 24.x and 26.x.

## Typed keys

Opt in to keys that are checked at build time by declaring the catalog the app ships, usually its English one:

```ts
// resources/js/i18n.d.ts
import type en from '../../lang/en.json';

declare module '@went.tf/laravel-rust-i18n' {
    interface Register {
        translations: typeof en;
    }
}
```

`t`, `message`, `<Trans>` and `$t` then accept only keys of that catalog, so a typo or a removed key fails `tsc` /
`vue-tsc`. Without a `Register`, keys are plain strings. Only keys are checked, not the values a message expects, and a key
built at runtime needs a cast or a template-literal type. Enable `resolveJsonModule` in the app's `tsconfig.json`.

## Validating translations

Catch broken translations in CI instead of in production:

```ts
import { findInvalidMessages } from '@went.tf/laravel-rust-i18n';

expect(findInvalidMessages(JSON.parse(readFileSync('lang/ru.json', 'utf8')))).toEqual([]);
```

## Credits

- [laravel-vue-i18n](https://github.com/xiCO2k/laravel-vue-i18n) by Francisco Madeira and contributors, which inspired this
  package: it is what brought Laravel's translations to Vue and Inertia in the app this was extracted from.
