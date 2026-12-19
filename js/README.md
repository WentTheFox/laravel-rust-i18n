# @went.tf/laravel-rust-i18n

The frontend half of [laravel-rust-i18n](https://github.com/WentTheFox/laravel-rust-i18n): it formats the ICU
MessageFormat messages that a Laravel for Rust app shares as Inertia props. The message format, the Rust crate and the converter
for Laravel PHP language files are documented in the [main README](https://github.com/WentTheFox/laravel-rust-i18n#readme).

```sh
pnpm add @went.tf/laravel-rust-i18n
```

## Usage

```ts
import { useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue'; // or /inertia/react

const { t } = useTranslation();
t('profile.files', { count: 3 });
```

The same hook has Laravel's names, and ICU plurals by count:

```ts
const { __, trans, transChoice } = useTranslation();

__('Welcome back, {name}!', { name: 'Fox' }); // a whole string from lang/<locale>.json, shared as the namespace `*`
transChoice('profile.files', 3); // "{count, plural, one {# file} other {# files}}"
```

A key without a message is formatted as the message itself. There is no `one|many` plural syntax, see
[why](https://github.com/WentTheFox/laravel-rust-i18n#plurals-are-icu).

Messages are full ICU MessageFormat, matching the server: `plural` (with `=N`, `offset:` and CLDR categories), `select`,
`selectordinal`, `number` (named styles and `::` skeletons), `date` and `time`, nested arguments, `#` and `'` quoting. Pass
`Date` objects for date/time arguments, or Unix epoch milliseconds as a number.

In Vue, `app.use(i18nPlugin)` also adds `$t(key, values)` and `$tChoice(key, count, values)` to every template, for components that translate a lot and do not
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

## Typed keys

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

## Validating translations

Catch broken translations in CI instead of in production:

```ts
import { findInvalidMessages } from '@went.tf/laravel-rust-i18n';

expect(findInvalidMessages('ru', JSON.parse(readFileSync('lang/ru/profile.json', 'utf8')))).toEqual([]);
```

## Credits

- [laravel-vue-i18n](https://github.com/xiCO2k/laravel-vue-i18n) by Francisco Madeira and contributors, which inspired this
  package: it is what brought Laravel's translations to Vue and Inertia in the app this was extracted from.
- [FormatJS](https://github.com/formatjs/formatjs), whose `intl-messageformat` does the message formatting in the browser.
