import { Fragment, type PropType, type VNodeChild, defineComponent, h } from 'vue';
import { type TranslationSource, type Values, createTranslator, formatRich } from './index.js';

/**
 * Builds the Vue side of the translations around a source of `{ locale, translations }`.
 * `useSource` runs inside `setup()` and returns a function that reads the current state:
 *
 *     export const { useTranslation, Trans } = createI18n(() => {
 *         const page = usePage();
 *         return () => page.props;
 *     });
 *
 * `@went.tf/laravel-rust-i18n/inertia/vue` does exactly that for Inertia.
 */
export function createI18n(useSource: () => () => TranslationSource) {
    function useTranslation() {
        return createTranslator(useSource());
    }

    /**
     * Renders a message whose `<tag>text</tag>` pairs are filled by slots of the same name:
     *
     *     <Trans i18n-key="profile.intro">
     *         <template #t1="{ text }"><a href="/settings">{{ text }}</a></template>
     *     </Trans>
     *
     * A tag without a slot renders its text. A slot receives `text` (the tag's content as a string) and `chunks` (the
     * rendered content, which may include nested tags).
     */
    const Trans = defineComponent({
        name: 'Trans',
        props: {
            i18nKey: { type: String, required: true },
            values: { type: Object as PropType<Values>, default: () => ({}) },
        },
        setup(props, { slots }) {
            const { message, locale } = useTranslation();

            return () => {
                const text = message(props.i18nKey);

                if (text === undefined) {
                    return props.i18nKey;
                }

                return h(
                    Fragment,
                    formatRich<VNodeChild>(locale(), text, props.values, (tag, chunks) => {
                        const slot = slots[tag];

                        return slot
                            ? (slot({
                                  text: chunks.filter((chunk) => typeof chunk === 'string').join(''),
                                  chunks,
                              }) as VNodeChild[])
                            : chunks;
                    }),
                );
            };
        },
    });

    return { useTranslation, Trans };
}
