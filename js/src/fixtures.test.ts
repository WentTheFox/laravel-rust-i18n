import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { type Messages, createTranslator, findInvalidMessages } from './index.js';

// The catalogs the Rust crate's own tests load (tests/fixtures/lang): both halves must agree on what they mean
const langDirectory = join(import.meta.dirname, '../../tests/fixtures/lang');

const catalogs: Record<string, Messages> = Object.fromEntries(
    readdirSync(langDirectory, { withFileTypes: true })
        .filter((entry) => entry.isDirectory())
        .map((locale) => [
            locale.name,
            Object.fromEntries(
                readdirSync(join(langDirectory, locale.name))
                    .filter((file) => file.endsWith('.json'))
                    .map((file) => [
                        file.replace(/\.json$/, ''),
                        JSON.parse(readFileSync(join(langDirectory, locale.name, file), 'utf8')) as Messages,
                    ]),
            ),
        ]),
);

const translatorFor = (locale: string) =>
    createTranslator(() => ({ locale, translations: catalogs[locale] ?? {} }));

describe('the fixture catalogs shared with the Rust crate', () => {
    it('are found', () => {
        expect(Object.keys(catalogs).sort()).toEqual(['en', 'pt_BR', 'ru']);
    });

    it.each(Object.keys(catalogs))('%s contains only valid ICU messages', (locale) => {
        expect(findInvalidMessages(locale, catalogs[locale] ?? {})).toEqual([]);
    });

    it('format to what the Rust tests expect', () => {
        expect(translatorFor('en').t('app.greeting', { name: 'Fox' })).toBe('Hello Fox');
        expect(translatorFor('ru').t('app.greeting', { name: 'Лис' })).toBe('Привет, Лис');
        expect(translatorFor('pt_BR').t('app.greeting', { name: 'Raposa' })).toBe('Olá, Raposa');
        expect(translatorFor('en').t('app.days', { count: 1 })).toBe('1 day');
        expect(translatorFor('en').t('app.days', { count: 5 })).toBe('5 days');
    });
});
