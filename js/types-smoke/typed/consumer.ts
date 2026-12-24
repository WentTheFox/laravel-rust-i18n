// The same built package, in a program that registers a catalog: only the keys of that catalog are valid.
// Run `pnpm run build` first; `pnpm run types:smoke` compiles this file.
import { type Messages, type TranslationSource, createTranslator } from '@went.tf/laravel-rust-i18n';
import { type TransProps, createI18n as createReactI18n } from '@went.tf/laravel-rust-i18n/react';
import { createI18n as createVueI18n } from '@went.tf/laravel-rust-i18n/vue';

// The shape of an imported lang/en.json
type English = {
    'nav.home': string;
    'files.count': { one: string; other: string };
    'Save changes.': string;
};

declare module '@went.tf/laravel-rust-i18n' {
    interface Register {
        translations: English;
    }
}

const source: () => TranslationSource = () => ({ locale: 'en', translations: {} as Messages });
const { t, message, __, transChoice } = createTranslator(source);

__('Save changes.');
transChoice('files.count', 3);
t('nav.home', { count: 1 });
message('nav.home');

// @ts-expect-error a whole string that is not in the catalog
__('Save nothing.');
// @ts-expect-error a typo
t('nav.hom');
// @ts-expect-error a key that does not exist at all
message('missing.key');

const props: TransProps = { i18nKey: 'nav.home' };
// @ts-expect-error the React Trans checks its key too
const badProps: TransProps = { i18nKey: 'nav.nope' };

const { i18nPlugin } = createVueI18n(() => source);
const react = createReactI18n(() => source);

export { badProps, i18nPlugin, props, react };
