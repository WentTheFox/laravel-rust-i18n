import { usePage } from '@inertiajs/react';
import type { TranslationSource } from './index.js';
import { createI18n } from './react.js';

/**
 * `useTranslation()` and `<Trans>` bound to the Inertia page props `locale` and `translations`, which the server shares
 * from `lang::locale` and `laravel_rust_i18n::laravel::translations`.
 */
export const { useTranslation, Trans } = createI18n(() => {
    const page = usePage<TranslationSource & Record<string, unknown>>();

    return () => page.props;
});
