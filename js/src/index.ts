/** A message with a form per CLDR plural category (or exact number, such as `=0`), as the framework writes plurals. */
export interface PluralMessage {
    other: string;
    /** The language of the forms, when they were filled in from another one than the page's. */
    locale?: string;
    [form: string]: string | undefined;
}

export type Message = string | PluralMessage;

/** The flat catalog the server shares: `{ "nav.home": "Home", "files": { "one": "…", "other": "…" } }`. */
export interface Messages {
    [key: string]: Message;
}

/** What a page shares for translation: the locale and the messages from `laravel_rust_i18n::laravel::translations`. */
export interface TranslationSource {
    locale: string;
    translations: Messages;
}

/**
 * Opt in to checked keys by declaring the catalog the app ships, usually its English file:
 *
 *     import type en from '../../lang/en.json';
 *
 *     declare module '@went.tf/laravel-rust-i18n' {
 *         interface Register {
 *             translations: typeof en;
 *         }
 *     }
 *
 * Every key then has to exist in that catalog, so a typo or a removed key fails the type check.
 */
// eslint-disable-next-line @typescript-eslint/no-empty-object-type -- extended by the app through declaration merging
export interface Register {}

/** Any string until the app declares a `Register`ed catalog, then only that catalog's keys. */
export type TranslationKey = Register extends { translations: infer T } ? keyof T & string : string;

export type Values = Record<string, string | number>;

export type TagHandler<T> = (tag: string, chunks: Array<string | T>) => string | T | Array<string | T>;

const FORM = /^(zero|one|two|few|many|other|=-?\d+(\.\d+)?)$/;

/** The BCP 47 language tag of a locale as the server spells it: `pt_BR` becomes `pt-BR`. */
export function languageTag(locale: string): string {
    return locale.replace(/_/g, '-');
}

const rules = new Map<string, Intl.PluralRules | undefined>();

function category(locale: string, count: number): string | undefined {
    if (!rules.has(locale)) {
        try {
            rules.set(locale, new Intl.PluralRules(languageTag(locale)));
        } catch {
            rules.set(locale, undefined);
        }
    }

    return rules.get(locale)?.select(count);
}

/** The text of a message for `count`: the form for that number, then for its category, and then `other`. */
function choose(locale: string, message: Message, count: string | number | undefined): string {
    if (typeof message === 'string') {
        return message;
    }
    if (count === undefined) {
        return message.other;
    }

    const form = category(message.locale ?? locale, Number(count));

    return message[`=${count}`] ?? (form === undefined ? undefined : message[form]) ?? message.other;
}

const capitalize = (value: string) => value.charAt(0).toUpperCase() + value.slice(1);

/** Fills in `:name`, `:Name` (capitalized) and `:NAME` (in capitals). A placeholder without a value stays as written. */
function replace(text: string, values: Values): string {
    const entries = Object.entries(values).map(([name, value]) => [name, String(value)] as const);

    return text.replace(/:([A-Za-z0-9_]+)/g, (written, placeholder: string) => {
        const exact = entries.find(([name]) => name === placeholder);
        if (exact) {
            return exact[1];
        }

        for (const [name, value] of entries) {
            if (placeholder === capitalize(name)) {
                return capitalize(value);
            }
            if (placeholder === name.toUpperCase()) {
                return value.toUpperCase();
            }
        }

        return written;
    });
}

interface Tag {
    name: string;
    children: Array<string | Tag>;
}

/** Splits a text at its `<tag>…</tag>` pairs, or returns nothing when they do not pair up. */
function parseTags(text: string): Array<string | Tag> | undefined {
    const root: Tag = { name: '', children: [] };
    const open = [root];

    // The split keeps the captures, so the parts are: text, slash, name, text, slash, name, …, text
    const parts = text.split(/<(\/?)([A-Za-z][\w.-]*)>/);

    for (let index = 0; index < parts.length; index += 3) {
        const current = open[open.length - 1] as Tag;
        if (parts[index]) {
            current.children.push(parts[index] as string);
        }

        const name = parts[index + 2];
        if (name === undefined) {
            break;
        }

        if (parts[index + 1] === '') {
            const tag = { name, children: [] };
            current.children.push(tag);
            open.push(tag);
        } else if (open.length > 1 && current.name === name) {
            open.pop();
        } else {
            return undefined;
        }
    }

    return open.length === 1 ? root.children : undefined;
}

/** Joins neighboring texts, so that a tag without a handler does not split the sentence around it. */
function merge<T>(chunks: Array<string | T>): Array<string | T> {
    return chunks.reduce<Array<string | T>>((merged, chunk) => {
        const last = merged[merged.length - 1];
        if (typeof chunk === 'string' && typeof last === 'string') {
            merged[merged.length - 1] = last + chunk;
        } else {
            merged.push(chunk);
        }

        return merged;
    }, []);
}

function render<T>(nodes: Array<string | Tag>, values: Values, handleTag: TagHandler<T>): Array<string | T> {
    return merge(
        nodes.flatMap((node): Array<string | T> => {
            if (typeof node === 'string') {
                return [replace(node, values)];
            }

            const result = handleTag(node.name, render(node.children, values, handleTag));

            return Array.isArray(result) ? result : [result];
        }),
    );
}

function rich<T>(text: string, values: Values, handleTag: TagHandler<T>): Array<string | T> {
    const nodes = parseTags(text);

    // Placeholders are filled after the tags are found, so a value cannot add a tag
    return nodes ? render(nodes, values, handleTag) : [replace(text, values)];
}

/**
 * Formats a message whose `<tag>…</tag>` pairs are rendered by `handleTag`. A plural picks its form by `values.count`.
 * A message whose tags do not pair up is returned as text, so a bad translation shows up instead of breaking the page.
 */
export function formatRich<T>(
    locale: string,
    message: Message,
    values: Values,
    handleTag: TagHandler<T>,
): Array<string | T> {
    return rich(choose(locale, message, values.count), values, handleTag);
}

/** Formats a message as plain text, keeping the content of any tags. */
export function formatText(locale: string, message: Message, values: Values = {}): string {
    return formatRich<string>(locale, message, values, (_, chunks) => chunks).join('');
}

/**
 * Looks messages up in the shared catalog. `source` is read on every call, so it can return reactive state.
 */
export function createTranslator(source: () => TranslationSource) {
    function message(key: TranslationKey): Message | undefined {
        const { translations } = source();

        return Object.hasOwn(translations, key as string) ? translations[key as string] : undefined;
    }

    /**
     * Translates a key, such as `'nav.home'` or a whole sentence such as `'Welcome back, :name!'`. A key without a
     * message is formatted as the message itself.
     */
    function t(key: TranslationKey, values: Values = {}): string {
        return formatText(source().locale, message(key) ?? (key as string), values);
    }

    /**
     * Translates a plural by `count`, filling in `:count` too. Pass `count` in `values` to write the number another way,
     * such as `{ count: '1,204' }`.
     */
    function transChoice(key: TranslationKey, count: number, values: Values = {}): string {
        const text = choose(source().locale, message(key) ?? (key as string), count);

        return rich<string>(text, { count, ...values }, (_, chunks) => chunks).join('');
    }

    return {
        t,
        /** The same as `t`, by Laravel's name. */
        __: t,
        /** The same as `t`, by Laravel's name. */
        trans: t,
        transChoice,
        message,
        locale: () => source().locale,
        tag: () => languageTag(source().locale),
    };
}

/**
 * Checks every message of a catalog and returns `key: reason` for the broken ones: tags that do not pair up, and plurals
 * without an `other` form or with an unknown one. Run it over `lang/*.json` in a test so a broken translation fails CI
 * instead of showing up in production.
 */
export function findInvalidMessages(messages: Record<string, unknown>): string[] {
    return Object.entries(messages).flatMap(([key, message]) => {
        if (typeof message === 'string') {
            return parseTags(message) ? [] : [`${key}: tags do not pair up`];
        }
        if (typeof message !== 'object' || message === null) {
            return [`${key}: not a string or a plural`];
        }

        const forms = Object.entries(message).filter(([form]) => form !== 'locale');
        const problems = forms.flatMap(([form, text]) => {
            if (!FORM.test(form)) {
                return [`${key}: unknown plural form ${form}`];
            }

            return typeof text === 'string' && parseTags(text) ? [] : [`${key}: broken plural form ${form}`];
        });

        return Object.hasOwn(message, 'other') ? problems : [...problems, `${key}: a plural without other`];
    });
}
