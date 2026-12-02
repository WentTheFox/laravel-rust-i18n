import { createElement } from 'react';
import { renderToString } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { type TagProps, type TransProps, createI18n } from './react.js';

const translations = {
    test: {
        afterText: 'We do this (<t1>GDPR Article 6(1)(f)</t1>).',
        atStart: '<t0></t0> operates the site',
        reordered: '<t1>GDPR Article 6(1)(f)</t1> is why we do this.',
        adjacent: '<t0></t0>–<t2></t2>',
        withValue: 'Hello <t1>{name}</t1>',
        plural: '{count, plural, one {<t1>#</t1> day} other {<t1>#</t1> days}}',
        nested: '<t1>outer <t2>inner</t2></t1>',
        broken: 'Unclosed <t1>tag',
    },
};

const { Trans, useTranslation } = createI18n(() => () => ({ locale: 'en', translations }));

const render = (props: TransProps) => renderToString(createElement(Trans, props));

const link = ({ text }: TagProps) => createElement('a', { href: '#x' }, text);

describe('Trans (React)', () => {
    it('fills a tag after leading text from the render function of the same name', () => {
        const html = render({ i18nKey: 'test.afterText', tags: { t1: link } });

        expect(html).toContain('We do this (');
        expect(html).toContain('<a href="#x">GDPR Article 6(1)(f)</a>');
        expect(html).toContain(').');
    });

    it('fills an empty tag at the very start of the string', () => {
        const html = render({ i18nKey: 'test.atStart', tags: { t0: () => createElement('b', null, 'Developer') } });

        expect(html).toContain('<b>Developer</b>');
        expect(html).toContain(' operates the site');
    });

    it('does not depend on where a tag sits in the string', () => {
        const html = render({ i18nKey: 'test.reordered', tags: { t1: link } });

        expect(html).toContain('<a href="#x">GDPR Article 6(1)(f)</a> is why we do this.');
    });

    it('fills adjacent tags separately', () => {
        const html = render({
            i18nKey: 'test.adjacent',
            tags: { t0: () => createElement('i', null, 'A'), t2: () => createElement('u', null, 'B') },
        });

        expect(html).toContain('<i>A</i>');
        expect(html).toContain('<u>B</u>');
    });

    it('formats values inside a tag', () => {
        const html = render({ i18nKey: 'test.withValue', values: { name: 'Ann' }, tags: { t1: link } });

        expect(html).toContain('<a href="#x">Ann</a>');
    });

    it('works inside a plural', () => {
        expect(render({ i18nKey: 'test.plural', values: { count: 1 }, tags: { t1: link } })).toContain(
            '<a href="#x">1</a> day',
        );
        expect(render({ i18nKey: 'test.plural', values: { count: 3 }, tags: { t1: link } })).toContain(
            '<a href="#x">3</a> days',
        );
    });

    it('passes nested tags to the outer one as children', () => {
        const html = render({
            i18nKey: 'test.nested',
            tags: {
                t1: ({ children }) => createElement('section', null, children),
                t2: ({ text }) => createElement('em', null, text),
            },
        });

        expect(html).toContain('<section>outer <em>inner</em></section>');
    });

    it('renders the text of a tag that has no render function', () => {
        expect(render({ i18nKey: 'test.afterText' })).toContain('We do this (GDPR Article 6(1)(f)).');
    });

    it('renders the raw message when it cannot be parsed', () => {
        expect(render({ i18nKey: 'test.broken' })).toContain('Unclosed &lt;t1&gt;tag');
    });

    it('renders the key for a missing translation', () => {
        expect(render({ i18nKey: 'test.missing' })).toContain('test.missing');
    });
});

describe('Trans (React), more', () => {
    it('shows a message as written when a value it needs is missing', () => {
        expect(render({ i18nKey: 'test.withValue' })).toContain('Hello &lt;t1&gt;{name}&lt;/t1&gt;');
    });

    it('does not need values or tags for a message without placeholders', () => {
        expect(render({ i18nKey: 'test.afterText' })).toContain('We do this (GDPR Article 6(1)(f)).');
    });

    it('gives a tag function the plain text of nested tags and the rendered children', () => {
        const seen: TagProps[] = [];

        render({
            i18nKey: 'test.nested',
            tags: {
                t1: (props) => {
                    seen.push(props);
                    return props.text;
                },
                t2: ({ text }) => createElement('b', null, text),
            },
        });

        expect(seen).toHaveLength(1);
        expect(seen[0]?.text).toBe('outer ');
    });

    it('formats with the locale of the source', () => {
        const russian = createI18n(() => () => ({
            locale: 'ru',
            translations: { files: '{count, plural, one {# файл} few {# файла} many {# файлов} other {# файла}}' },
        }));
        const renderRussian = (count: number) =>
            renderToString(createElement(russian.Trans, { i18nKey: 'files', values: { count } }));

        expect(renderRussian(1)).toContain('1 файл');
        expect(renderRussian(3)).toContain('3 файла');
        expect(renderRussian(5)).toContain('5 файлов');
    });

    it('follows a source that changes between renders', () => {
        let current = { locale: 'en', translations: { greeting: 'Hello' } };
        const changing = createI18n(() => () => current);

        expect(renderToString(createElement(changing.Trans, { i18nKey: 'greeting' }))).toContain('Hello');

        current = { locale: 'en', translations: { greeting: 'Hi again' } };

        expect(renderToString(createElement(changing.Trans, { i18nKey: 'greeting' }))).toContain('Hi again');
    });

    it('does not warn about missing keys when a message renders several pieces', () => {
        const errors: unknown[] = [];
        const original = console.error;
        console.error = (...args: unknown[]) => errors.push(args);

        try {
            render({ i18nKey: 'test.adjacent', tags: { t0: () => 'a', t2: () => 'b' } });
        } finally {
            console.error = original;
        }

        expect(errors).toEqual([]);
    });
});

describe('useTranslation (React)', () => {
    it('translates inside a component', () => {
        const Probe = () => createElement('p', null, useTranslation().t('test.withValue', { name: 'Fox' }));

        expect(renderToString(createElement(Probe))).toContain('Hello Fox');
    });

    it('exposes the locale and the raw message', () => {
        const Probe = () => {
            const { locale, message } = useTranslation();

            return createElement('p', null, `${locale()}|${message('test.broken')}`);
        };

        expect(renderToString(createElement(Probe))).toContain('en|Unclosed ');
    });
});
