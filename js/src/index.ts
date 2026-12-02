import { IntlMessageFormat } from 'intl-messageformat';

export interface Messages {
    [key: string]: string | Messages;
}

/** What a page shares for translation: the locale and the namespaces from `Translator::namespaces`. */
export interface TranslationSource {
    locale: string;
    translations: Messages;
}

/**
 * Opt in to checked keys by declaring the catalog the app ships, usually its English file:
 *
 *     import type en from '../../lang/en/_index.json';
 *
 *     declare module '@went.tf/laravel-rust-i18n' {
 *         interface Register {
 *             translations: typeof en;
 *         }
 *     }
 *
 * Every key then has to be a dot path that exists in that catalog, so a typo or a removed key fails the type check.
 */
// eslint-disable-next-line @typescript-eslint/no-empty-object-type -- extended by the app through declaration merging
export interface Register {}

/** The dot paths of the messages in a catalog, e.g. `profile.apiKeys.create.title`. */
export type Paths<T> = T extends string
    ? never
    : { [K in keyof T & string]: T[K] extends string ? K : `${K}.${Paths<T[K]>}` }[keyof T & string];

/** Any string until the app declares a `Register`ed catalog, then only the paths of that catalog. */
export type TranslationKey = Register extends { translations: infer T } ? Paths<T> : string;

export type Values = Record<string, string | number>;

export type TagHandler<T> = (tag: string, chunks: Array<string | T>) => string | T | Array<string | T>;

/** The BCP 47 language tag of a locale as the server spells it: `pt_BR` becomes `pt-BR`. */
export function languageTag(locale: string): string {
    return locale.replace(/_/g, '-');
}

const formatters = new Map<string, IntlMessageFormat>();

function formatter(locale: string, message: string): IntlMessageFormat {
    const cacheKey = `${locale}\0${message}`;
    let cached = formatters.get(cacheKey);

    if (!cached) {
        cached = new IntlMessageFormat(message, languageTag(locale));
        formatters.set(cacheKey, cached);
    }

    return cached;
}

/**
 * Formats an ICU message whose `<tag>…</tag>` pairs are rendered by `handleTag`. A message that cannot be parsed or
 * formatted is returned as written, so a bad translation shows up as text instead of breaking the page.
 *
 * Tag names must start with a letter (FormatJS rejects numeric ones), which is why converted messages use `<t0>`.
 */
export function formatRich<T>(
    locale: string,
    message: string,
    values: Values,
    handleTag: TagHandler<T>,
): Array<string | T> {
    const tags = Object.fromEntries(
        [...message.matchAll(/<([A-Za-z][\w.-]*)>/g)].map(([, tag]) => [
            tag,
            (chunks: Array<string | T>) => handleTag(tag as string, chunks),
        ]),
    );

    try {
        const result = formatter(locale, message).format<T>({ ...values, ...tags });

        return Array.isArray(result) ? result : [result];
    } catch {
        return [message];
    }
}

/** Formats an ICU message as plain text, keeping the content of any tags. */
export function formatText(locale: string, message: string, values: Values = {}): string {
    return formatRich<string>(locale, message, values, (_, chunks) => chunks).join('');
}

/**
 * Looks messages up in the shared namespaces. `source` is read on every call, so it can return reactive state.
 */
export function createTranslator(source: () => TranslationSource) {
    function message(key: TranslationKey): string | undefined {
        const found = (key as string)
            .split('.')
            .reduce<string | Messages | undefined>(
                (node, segment) => (typeof node === 'object' ? node[segment] : undefined),
                source().translations,
            );

        return typeof found === 'string' ? found : undefined;
    }

    /** Translates a key, returning the key itself when there is no message for it. */
    function t(key: TranslationKey, values: Values = {}): string {
        const found = message(key);

        return found === undefined ? (key as string) : formatText(source().locale, found, values);
    }

    return { t, message, locale: () => source().locale, tag: () => languageTag(source().locale) };
}

/**
 * Checks every message of a catalog and returns `path: reason` for the ones that are not valid ICU MessageFormat.
 * Run it over `lang/<locale>/*.json` in a test so a broken translation fails CI instead of showing up in production.
 */
export function findInvalidMessages(locale: string, messages: Messages, path = ''): string[] {
    return Object.entries(messages).flatMap(([key, node]) => {
        const here = path ? `${path}.${key}` : key;

        if (typeof node !== 'string') {
            return findInvalidMessages(locale, node, here);
        }

        try {
            formatter(locale, node);
            return [];
        } catch (error) {
            return [`${here}: ${(error as Error).message.split('\n')[0]}`];
        }
    });
}
