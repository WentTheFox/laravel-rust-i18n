import { usePage } from '@inertiajs/vue3';
import type { TranslationSource } from './index.js';
import { createI18n } from './vue.js';

// Makes the declaration file load the `$t` type that `./vue.js` adds to every component
export type { TranslateChoiceFunction, TranslateFunction } from './vue.js';

/**
 * `useTranslation()`, `<Trans>` and the `$t` plugin bound to the Inertia page props `locale` and `translations`, which the server shares
 * from `lang::locale` and `laravel_rust_i18n::laravel::translations`.
 */
export const { useTranslation, Trans, i18nPlugin } = createI18n(() => {
    const page = usePage<TranslationSource & Record<string, unknown>>();

    return () => page.props;
});
