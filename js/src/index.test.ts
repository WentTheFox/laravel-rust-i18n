import { describe, expect, it } from 'vitest';
import { createTranslator, findInvalidMessages, formatRich, formatText, languageTag } from './index.js';

const translations = {
    app: {
        greeting: 'Hello {name}',
        days: '{count, plural, one {# day} other {# days}}',
        link: 'Read <t1>the docs</t1> first',
    },
};

describe('formatText', () => {
    it('replaces values', () => {
        expect(formatText('en', 'Hello {name}', { name: 'Fox' })).toBe('Hello Fox');
    });

    it('selects plural forms by the CLDR rules of the locale', () => {
        const message = '{count, plural, one {# файл} few {# файла} many {# файлов} other {# файла}}';

        expect(formatText('ru', message, { count: 1 })).toBe('1 файл');
        expect(formatText('ru', message, { count: 3 })).toBe('3 файла');
        expect(formatText('ru', message, { count: 5 })).toBe('5 файлов');
    });

    it('accepts underscored locale codes', () => {
        expect(formatText('pt_BR', 'Olá {name}', { name: 'Raposa' })).toBe('Olá Raposa');
    });

    it('keeps the content of tags', () => {
        expect(formatText('en', 'Read <t1>the docs</t1> first')).toBe('Read the docs first');
    });

    it('returns a message it cannot parse as written', () => {
        expect(formatText('en', 'Unclosed <t1>tag')).toBe('Unclosed <t1>tag');
    });
});

describe('formatRich', () => {
    it('hands each tag to the handler by name', () => {
        const result = formatRich<string>('en', 'a <t1>b</t1> c', {}, (tag, chunks) => [`[${tag}:`, ...chunks, ']']);

        expect(result.join('')).toBe('a [t1:b] c');
    });
});

describe('createTranslator', () => {
    const { t, message, locale } = createTranslator(() => ({ locale: 'en', translations }));

    it('translates nested keys', () => {
        expect(t('app.greeting', { name: 'Fox' })).toBe('Hello Fox');
        expect(t('app.days', { count: 2 })).toBe('2 days');
    });

    it('returns the key when the message is missing', () => {
        expect(t('app.missing')).toBe('app.missing');
        expect(t('app')).toBe('app');
    });

    it('exposes raw messages and the locale', () => {
        expect(message('app.link')).toBe('Read <t1>the docs</t1> first');
        expect(message('app.nope')).toBeUndefined();
        expect(locale()).toBe('en');
    });

    it('does not look inside a message', () => {
        expect(t('app.greeting.deeper')).toBe('app.greeting.deeper');
        expect(message('app.greeting.deeper')).toBeUndefined();
    });

    it('formats numbers by the locale', () => {
        expect(formatText('en', '{n, number}', { n: 1234567.5 })).toBe('1,234,567.5');
        expect(formatText('de', '{n, number}', { n: 1234567.5 })).toBe('1.234.567,5');
    });

    it('formats number skeletons', () => {
        expect(formatText('en', '{price, number, ::currency/USD .00}', { price: 79 })).toBe('$79.00');
        expect(formatText('en', '{discount, number, ::percent .#}', { discount: 0.166 })).toBe('16.6%');
        expect(formatText('en', '{seats, number, ::compact-short}', { seats: 12400 })).toBe('12K');
        expect(formatText('en', '{n, number, ::integer}', { n: 42 })).toBe('42');
    });

    it('formats dates and times', () => {
        const date = new Date(2026, 2, 15, 14, 30);

        expect(formatText('en', '{when, date, long}', { when: date })).toBe('March 15, 2026');
        expect(formatText('en', '{when, time, short}', { when: date })).toContain('2:30');
    });

    it('supports select, selectordinal, offset and nested arguments', () => {
        const pronoun = '{gender, select, female {her} male {his} other {their}}';

        expect(formatText('en', pronoun, { gender: 'female' })).toBe('her');
        expect(formatText('en', pronoun, { gender: 'unknown' })).toBe('their');
        expect(
            formatText('en', '{rank, selectordinal, one {#st} two {#nd} few {#rd} other {#th}}', { rank: 11 }),
        ).toBe('11th');
        expect(
            formatText('en', '{n, plural, offset:1 =1 {You liked this} one {You and one other liked this} other {You and # others liked this}}', {
                n: 3,
            }),
        ).toBe('You and 2 others liked this');
        expect(
            formatText(
                'en',
                '{gender, select, female {{count, plural, one {she shared # file} other {she shared # files}}} other {{count, plural, one {they shared # file} other {they shared # files}}}}',
                { gender: 'female', count: 2 },
            ),
        ).toBe('she shared 2 files');
    });

    it('handles apostrophe and brace escaping', () => {
        expect(formatText('en', "It''s {count, plural, one {# file} other {# files}}.", { count: 2 })).toBe("It's 2 files.");
        expect(formatText('en', "Use '{'variable'}' to interpolate values.")).toBe('Use {variable} to interpolate values.');
    });

    it('formats the same message for different locales without mixing them up', () => {
        const message = '{count, plural, one {# file} other {# files}}';

        expect(formatText('en', message, { count: 2 })).toBe('2 files');
        expect(formatText('ar', '{n, plural, zero {none} one {one} two {two} few {few} many {many} other {other}}', { n: 2 })).toBe('two');
        expect(formatText('en', message, { count: 1 })).toBe('1 file');
    });

    it('reads the source on every call, so reactive state is followed', () => {
        let current = { locale: 'en', translations: { a: 'one' } };
        const translator = createTranslator(() => current);

        expect(translator.t('a')).toBe('one');

        current = { locale: 'en', translations: { a: 'two' } };

        expect(translator.t('a')).toBe('two');
    });
});

describe('findInvalidMessages', () => {
    it('accepts valid catalogs', () => {
        expect(findInvalidMessages('en', translations)).toEqual([]);
    });

    it('reports the path of each broken message', () => {
        const broken = { ok: 'Fine', nested: { bad: '{count, plural, one {# day}', worse: 'Unclosed <t1>x' } };

        const invalid = findInvalidMessages('en', broken);

        expect(invalid).toHaveLength(2);
        expect(invalid[0]).toMatch(/^nested\.bad: /);
        expect(invalid[1]).toMatch(/^nested\.worse: /);
    });
});

describe('languageTag', () => {
    it('spells a server locale as a BCP 47 tag', () => {
        expect(languageTag('pt_BR')).toBe('pt-BR');
        expect(languageTag('sr_Latn_RS')).toBe('sr-Latn-RS');
        expect(languageTag('en')).toBe('en');
    });

    it('is what a translator reports for its locale', () => {
        expect(createTranslator(() => ({ locale: 'pt_BR', translations: {} })).tag()).toBe('pt-BR');
    });
});

describe('Laravel-style helpers', () => {
    const translator = createTranslator(() => ({
        locale: 'ru',
        translations: {
            '*': { 'Save. Now.': 'Сохранить. Сейчас.', 'Hello {name}': 'Привет, {name}' },
            app: { files: '{count, plural, one {# файл у {name}} few {# файла у {name}} many {# файлов у {name}} other {# файла у {name}}}' },
        },
    }));

    it('finds whole-string keys, dots included', () => {
        expect(translator.__('Save. Now.')).toBe('Сохранить. Сейчас.');
        expect(translator.trans('Hello {name}', { name: 'Лис' })).toBe('Привет, Лис');
    });

    it('formats a key without a message as the message itself', () => {
        expect(translator.__('Goodbye {name}', { name: 'Fox' })).toBe('Goodbye Fox');
    });

    it('chooses the ICU plural of count', () => {
        expect(translator.transChoice('app.files', 1, { name: 'Лиса' })).toBe('1 файл у Лиса');
        expect(translator.transChoice('app.files', 3, { name: 'Лиса' })).toBe('3 файла у Лиса');
        expect(translator.transChoice('app.files', 5, { name: 'Лиса' })).toBe('5 файлов у Лиса');
    });

    it('does not read Laravel pipe plurals', () => {
        expect(translator.transChoice('apple|apples', 2)).toBe('apple|apples');
    });
});
