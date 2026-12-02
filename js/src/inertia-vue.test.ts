import { createInertiaApp } from '@inertiajs/vue3';
import { renderToString } from '@vue/server-renderer';
import { describe, expect, it } from 'vitest';
import { createSSRApp, defineComponent, h } from 'vue';
import { Trans, useTranslation } from './inertia-vue.js';

const translations = {
    home: {
        title: 'Welcome, {name}',
        files: '{count, plural, one {# file} other {# files}}',
        terms: 'Read the <t1>terms</t1> first',
    },
};

const Home = defineComponent({
    setup() {
        const { t, locale } = useTranslation();

        return () =>
            h('main', [
                h('h1', t('home.title', { name: 'Fox' })),
                h('p', { class: 'files' }, t('home.files', { count: 3 })),
                h('p', { class: 'locale' }, locale()),
                h(Trans, { i18nKey: 'home.terms' }, { t1: ({ text }: { text: string }) => h('a', { href: '/terms' }, text) }),
            ]);
    },
});

// createInertiaApp is overloaded for the browser, for SSR and for automatic setup, and TypeScript picks the browser
// overload for the callbacks below. The SSR overload is the one in use here, so it is typed at this one call.
const renderInertiaApp = createInertiaApp as unknown as (options: {
    page: { component: string; props: Record<string, unknown>; url: string; version: null };
    render: typeof renderToString;
    resolve: () => unknown;
    setup: (options: { App: never; props: never; plugin: never }) => unknown;
}) => Promise<{ body: string }>;

/** Server-renders a page through the real Inertia app, the way the SSR server of an application does. */
async function renderPage(props: Record<string, unknown>) {
    const { body } = await renderInertiaApp({
        page: { component: 'Home', props: { errors: {}, ...props }, url: '/', version: null },
        render: renderToString,
        resolve: () => Home,
        setup: ({ App, props, plugin }) => createSSRApp({ render: () => h(App, props) }).use(plugin),
    });

    return body;
}

describe('the Inertia adapter for Vue', () => {
    it('translates from the locale and translations the server shared', async () => {
        const html = await renderPage({ locale: 'en', translations });

        expect(html).toContain('<h1>Welcome, Fox</h1>');
        expect(html).toContain('3 files');
        expect(html).toContain('<p class="locale">en</p>');
    });

    it('fills tags through slots', async () => {
        const html = await renderPage({ locale: 'en', translations });

        expect(html).toContain('Read the <a href="/terms">terms</a> first');
    });

    it('uses the shared locale for plural rules and number formatting', async () => {
        const html = await renderPage({
            locale: 'ru',
            translations: {
                home: {
                    ...translations.home,
                    files: '{count, plural, one {# файл} few {# файла} many {# файлов} other {# файла}}',
                },
            },
        });

        expect(html).toContain('3 файла');
        expect(html).toContain('<p class="locale">ru</p>');
    });

    it('renders each page from its own props', async () => {
        const first = await renderPage({ locale: 'en', translations });
        const second = await renderPage({ locale: 'en', translations: { home: { ...translations.home, title: 'Hi, {name}' } } });

        expect(first).toContain('Welcome, Fox');
        expect(second).toContain('Hi, Fox');
    });

    it('shows the key for a message the server did not share', async () => {
        const html = await renderPage({ locale: 'en', translations: {} });

        expect(html).toContain('<h1>home.title</h1>');
        expect(html).toContain('home.terms');
    });
});
