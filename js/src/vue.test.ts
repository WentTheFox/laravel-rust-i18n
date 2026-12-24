import { renderToString } from '@vue/server-renderer';
import { describe, expect, it } from 'vitest';
import { createSSRApp, h } from 'vue';
import { createI18n } from './vue.js';

const translations = {
    'test.afterText': 'We do this (<t1>GDPR Article 6(1)(f)</t1>).',
    'test.atStart': '<t0></t0> operates the site',
    'test.reordered': '<t1>GDPR Article 6(1)(f)</t1> is why we do this.',
    'test.adjacent': '<t0></t0>–<t2></t2>',
    'test.withValue': 'Hello <t1>:name</t1>',
    'test.plural': { one: '<t1>:count</t1> day', other: '<t1>:count</t1> days' },
    'test.broken': 'Unclosed <t1>tag',
};

const { Trans, i18nPlugin } = createI18n(() => () => ({ locale: 'en', translations }));

const render = (key: string, slots: Record<string, (props: { text: string }) => unknown> = {}, values = {}) =>
    renderToString(createSSRApp({ render: () => h(Trans, { i18nKey: key, values }, slots) }));

const link = ({ text }: { text: string }) => h('a', { href: '#x' }, text);

describe('Trans', () => {
    it('fills a tag after leading text from the slot of the same name', async () => {
        const html = await render('test.afterText', { t1: link });

        expect(html).toContain('We do this (');
        expect(html).toContain('<a href="#x">GDPR Article 6(1)(f)</a>');
        expect(html).toContain(').');
    });

    it('fills an empty tag at the very start of the string', async () => {
        const html = await render('test.atStart', { t0: () => h('b', 'Developer') });

        expect(html).toContain('<b>Developer</b>');
        expect(html).toContain(' operates the site');
    });

    it('does not depend on where a tag sits in the string', async () => {
        const html = await render('test.reordered', { t1: link });

        expect(html).toContain('<a href="#x">GDPR Article 6(1)(f)</a> is why we do this.');
    });

    it('fills adjacent tags separately', async () => {
        const html = await render('test.adjacent', { t0: () => h('i', 'A'), t2: () => h('u', 'B') });

        expect(html).toContain('<i>A</i>');
        expect(html).toContain('<u>B</u>');
    });

    it('formats values inside a tag', async () => {
        const html = await render('test.withValue', { t1: link }, { name: 'Ann' });

        expect(html).toContain('<a href="#x">Ann</a>');
    });

    it('works inside a plural', async () => {
        expect(await render('test.plural', { t1: link }, { count: 1 })).toContain('<a href="#x">1</a> day');
        expect(await render('test.plural', { t1: link }, { count: 3 })).toContain('<a href="#x">3</a> days');
    });

    it('renders the text of a tag that has no slot', async () => {
        expect(await render('test.afterText')).toContain('We do this (GDPR Article 6(1)(f)).');
    });

    it('renders the raw message when it cannot be parsed', async () => {
        expect(await render('test.broken')).toContain('Unclosed &lt;t1&gt;tag');
    });

    it('renders the key for a missing translation', async () => {
        expect(await render('test.missing')).toContain('test.missing');
    });

    it('does not need values', async () => {
        const html = await renderToString(
            createSSRApp({ render: () => h(Trans, { i18nKey: 'test.afterText' }, { t1: link }) }),
        );

        expect(html).toContain('<a href="#x">GDPR Article 6(1)(f)</a>');
    });

    it('gives a slot the plain text and the rendered chunks of its tag', async () => {
        const seen: Array<{ text: string; chunks: unknown[] }> = [];
        const nested = createI18n(() => () => ({ locale: 'en', translations: { n: '<t1>a <t2>b</t2> c</t1>' } }));

        await renderToString(
            createSSRApp({
                render: () =>
                    h(
                        nested.Trans,
                        { i18nKey: 'n' },
                        {
                            t1: (props: { text: string; chunks: unknown[] }) => {
                                seen.push(props);
                                return props.text;
                            },
                            t2: ({ text }: { text: string }) => h('b', text),
                        },
                    ),
            }),
        );

        expect(seen).toHaveLength(1);
        expect(seen[0]?.text).toBe('a  c');
        expect(seen[0]?.chunks).toHaveLength(3);
    });

    it('formats with the locale of the source', async () => {
        const russian = createI18n(() => () => ({
            locale: 'ru',
            translations: { files: { one: ':count файл', few: ':count файла', many: ':count файлов', other: ':count файла' } },
        }));
        const renderRussian = (count: number) =>
            renderToString(createSSRApp({ render: () => h(russian.Trans, { i18nKey: 'files', values: { count } }) }));

        expect(await renderRussian(1)).toContain('1 файл');
        expect(await renderRussian(3)).toContain('3 файла');
        expect(await renderRussian(5)).toContain('5 файлов');
    });

    it('follows a source that changes between renders', async () => {
        let current = { locale: 'en', translations: { greeting: 'Hello' } };
        const changing = createI18n(() => () => current);
        const renderGreeting = () =>
            renderToString(createSSRApp({ render: () => h(changing.Trans, { i18nKey: 'greeting' }) }));

        expect(await renderGreeting()).toContain('Hello');

        current = { locale: 'en', translations: { greeting: 'Hi again' } };

        expect(await renderGreeting()).toContain('Hi again');
    });
});

describe('useTranslation (Vue)', () => {
    it('translates inside a component', async () => {
        const { useTranslation } = createI18n(() => () => ({ locale: 'en', translations }));
        const Probe = {
            setup() {
                const { t, locale } = useTranslation();

                return () => h('p', `${locale()}: ${t('test.withValue', { name: 'Fox' })}`);
            },
        };

        expect(await renderToString(createSSRApp(Probe))).toContain('en: Hello Fox');
    });
});

describe('i18nPlugin', () => {
    it('gives templates a $t that formats values', async () => {
        const app = createSSRApp({
            render() {
                return h('p', `${this.$t('test.plural', { count: 2 })}|${this.$t('test.missing')}`);
            },
        });
        app.use(i18nPlugin);

        const html = await renderToString(app);

        expect(html).toContain('|test.missing');
        expect(html).toContain('days');
    });

    it('gives templates a $tChoice for ICU plurals', async () => {
        const app = createSSRApp({
            render() {
                return h('p', this.$tChoice('test.plural', 2));
            },
        });
        app.use(i18nPlugin);

        expect(await renderToString(app)).toContain('days');
    });
});
