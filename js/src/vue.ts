import { Fragment, type Plugin, type PropType, type VNodeChild, defineComponent, h } from 'vue';
import { type TranslationKey, type TranslationSource, type Values, createTranslator, formatRich } from './index.js';

export type TranslateFunction = (key: TranslationKey, values?: Values) => string;
export type TranslateChoiceFunction = (key: TranslationKey, count: number, values?: Values) => string;

declare module 'vue' {
    interface ComponentCustomProperties {
        /** Translates a key in templates; installed with the `i18nPlugin` of `createI18n`. */
        $t: TranslateFunction;
        /** Translates a message with an ICU plural of `count` in templates; installed with `$t`. */
        $tChoice: TranslateChoiceFunction;
    }
}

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
 *
 * `i18nPlugin` (`app.use(i18nPlugin)`) adds `$t` to every template, for code that translates a lot in templates and does
 * not want `const { t } = useTranslation()` in each component. It reads the source when `useSource` is called by `use`, so
 * it follows the page like `useTranslation()` does.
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
            i18nKey: { type: String as PropType<TranslationKey>, required: true },
            values: { type: Object as PropType<Values>, default: () => ({}) },
        },
        setup(props, { slots }) {
            const { message, locale } = useTranslation();

            return () => {
                const text = message(props.i18nKey);

                if (text === undefined) {
                    return props.i18nKey as string;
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

    const i18nPlugin: Plugin = {
        install(app) {
            const { t, transChoice } = app.runWithContext(useTranslation);

            app.config.globalProperties.$t = t;
            app.config.globalProperties.$tChoice = transChoice;
        },
    };

    return { useTranslation, Trans, i18nPlugin };
}
