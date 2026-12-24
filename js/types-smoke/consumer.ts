// Compiled against the BUILT package (dist/*.d.ts) through its `exports` map, the way a consumer's project sees it.
// Run `pnpm run build` first; `pnpm run types:smoke` compiles this file.
import {
    type Messages,
    type TranslationSource,
    createTranslator,
    findInvalidMessages,
    formatRich,
    formatText,
} from '@went.tf/laravel-rust-i18n';
import { Trans as ReactTrans, useTranslation as useReactTranslation } from '@went.tf/laravel-rust-i18n/inertia/react';
import { Trans as VueTrans, useTranslation as useVueTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { type TagProps, type TransProps, createI18n as createReactI18n } from '@went.tf/laravel-rust-i18n/react';
import { createI18n as createVueI18n } from '@went.tf/laravel-rust-i18n/vue';

const source: () => TranslationSource = () => ({ locale: 'en', translations: {} as Messages });

const text: string = formatText('en', 'Hello :name', { name: 'Fox' });
const parts: Array<string | number> = formatRich<number>('en', 'a <t1>b</t1>', {}, () => 1);
const invalid: string[] = findInvalidMessages({});
const translator = createTranslator(source);
const translated: string = translator.t('a.b', { count: 1 });
const raw = translator.message('a.b');
const form: string | undefined = typeof raw === 'object' ? raw.other : raw;

const vue = createVueI18n(() => source);
const react = createReactI18n(() => source);
const props: TransProps = { i18nKey: 'a', values: { n: 1 }, tags: { t1: ({ text }: TagProps) => text } };

// @ts-expect-error `values` only accepts strings and numbers
formatText('en', 'x', { bad: {} });

export { form, invalid, parts, props, raw, react, ReactTrans, text, translated, useReactTranslation, useVueTranslation, vue, VueTrans };
