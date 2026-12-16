// The same built package, in a program that registers a catalog: only the paths of that catalog are valid keys.
// Run `pnpm run build` first; `pnpm run types:smoke` compiles this file.
import { type Messages, type TranslationSource, createTranslator } from '@went.tf/laravel-rust-i18n';
import { type TransProps, createI18n as createReactI18n } from '@went.tf/laravel-rust-i18n/react';
import { createI18n as createVueI18n } from '@went.tf/laravel-rust-i18n/vue';

// One file per namespace (lang/en/profile.json, lang/en/global.json) registers as `{ profile: typeof profile; global: typeof global }`,
// which is the shape of a combined lang/en/_index.json as well.
type Profile = { title: string; apiKeys: { create: { title: string } } };
type Global = { nav: { home: string } };
type Strings = { 'Save changes.': string };

declare module '@went.tf/laravel-rust-i18n' {
    interface Register {
        translations: { profile: Profile; global: Global; '*': Strings };
    }
}

const source: () => TranslationSource = () => ({ locale: 'en', translations: {} as Messages });
const { t, message, __, transChoice } = createTranslator(source);

__('Save changes.');
transChoice('profile.title', 3);
// @ts-expect-error a whole string that is not in the catalog
__('Save nothing.');

t('profile.title');
t('profile.apiKeys.create.title', { count: 1 });
message('global.nav.home');

// @ts-expect-error a typo in the last segment
t('profile.titel');
// @ts-expect-error a namespace is not a message
t('profile.apiKeys');
// @ts-expect-error a key that does not exist at all
message('missing.key');

const props: TransProps = { i18nKey: 'global.nav.home' };
// @ts-expect-error the React Trans checks its key too
const badProps: TransProps = { i18nKey: 'global.nav.nope' };

const { i18nPlugin } = createVueI18n(() => source);
const react = createReactI18n(() => source);
