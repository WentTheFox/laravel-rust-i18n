import { Fragment, type ReactNode, createElement } from 'react';
import { type TranslationKey, type TranslationSource, type Values, createTranslator, formatRich } from './index.js';

/** What a tag's render function receives: its content as plain `text`, and as rendered `children` (which may nest tags). */
export interface TagProps {
    text: string;
    children: ReactNode;
}

export interface TransProps {
    i18nKey: TranslationKey;
    values?: Values;
    /** A render function per tag name, e.g. `{ t1: ({ text }) => <a href="/terms">{text}</a> }`. A tag without one renders its text. */
    tags?: Record<string, (props: TagProps) => ReactNode>;
}

/**
 * Builds the React side of the translations around a source of `{ locale, translations }`.
 * `useSource` is a hook that returns a function reading the current state:
 *
 *     export const { useTranslation, Trans } = createI18n(() => {
 *         const page = usePage();
 *         return () => page.props;
 *     });
 *
 * `@went.tf/laravel-rust-i18n/inertia/react` does exactly that for Inertia.
 */
export function createI18n(useSource: () => () => TranslationSource) {
    function useTranslation() {
        return createTranslator(useSource());
    }

    /**
     * Renders a message whose `<tag>text</tag>` pairs are filled by the render function of the same name:
     *
     *     <Trans i18nKey="profile.terms" tags={{ t1: ({ text }) => <a href="/terms">{text}</a> }} />
     */
    function Trans({ i18nKey, values = {}, tags = {} }: TransProps) {
        const { message, locale } = useTranslation();
        const text = message(i18nKey);

        if (text === undefined) {
            return createElement(Fragment, null, i18nKey as string);
        }

        const nodes = formatRich<ReactNode>(locale(), text, values, (tag, chunks) => {
            const render = tags[tag];

            return render
                ? createElement(
                      Fragment,
                      null,
                      render({
                          text: chunks.filter((chunk) => typeof chunk === 'string').join(''),
                          children: createElement(Fragment, null, ...chunks),
                      }),
                  )
                : chunks;
        });

        // Spread as children, so React does not ask for a key on each piece
        return createElement(Fragment, null, ...nodes);
    }

    return { useTranslation, Trans };
}
