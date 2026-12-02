import { usePage } from '@inertiajs/vue3';
import type { TranslationSource } from './index.js';
import { createI18n } from './vue.js';

/**
 * `useTranslation()` and `<Trans>` bound to the Inertia page props `locale` and `translations`, which the server shares
 * from `Translator::resolve_locale` and `Translator::namespaces`.
 */
export const { useTranslation, Trans } = createI18n(() => {
    const page = usePage<TranslationSource & Record<string, unknown>>();

    return () => page.props;
});
