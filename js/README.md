# @went.tf/laravel-rust-i18n

The frontend half of [laravel-rust-i18n](https://github.com/WentTheFox/laravel-rust-i18n): it formats the ICU
MessageFormat messages that a Laravel for Rust app shares as Inertia props, with rich-text tags, Vue and React bindings,
and its own TypeScript definitions. ESM only; tested on Node 24.x and 26.x.

```sh
pnpm add @went.tf/laravel-rust-i18n
```

```ts
import { useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue'; // or /inertia/react

const { t } = useTranslation();
t('profile.files', { count: 3 }); // "3 files"
```

Rich text, where `<t1>…</t1>` in a message is filled by a slot (Vue) or a render function (React):

```vue
<Trans i18n-key="profile.terms">
    <template #t1="{ text }"><a href="/terms">{{ text }}</a></template>
</Trans>
```

```tsx
<Trans i18nKey="profile.terms" tags={{ t1: ({ text }) => <a href="/terms">{text}</a> }} />
```

| Import | Provides |
| --- | --- |
| `@went.tf/laravel-rust-i18n` | `formatText`, `formatRich`, `createTranslator`, `findInvalidMessages` (no framework needed) |
| `…/vue`, `…/react` | `createI18n(source)`: `useTranslation` and `Trans` around any `{ locale, translations }` source |
| `…/inertia/vue`, `…/inertia/react` | the same, bound to the Inertia page props `locale` and `translations` |

The Rust crate, the converter for Laravel PHP language files, and the message format are documented in the
[main README](https://github.com/WentTheFox/laravel-rust-i18n#readme).
