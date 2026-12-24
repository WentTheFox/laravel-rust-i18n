import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { type Messages, createTranslator, findInvalidMessages } from './index.js';

// The catalogs the Rust crate's own tests load (tests/fixtures/shared): both halves must agree on what they mean
const catalog = (locale: string) =>
    JSON.parse(
        readFileSync(join(import.meta.dirname, '../../tests/fixtures/shared', `${locale}.json`), 'utf8'),
    ) as Messages;

const english = createTranslator(() => ({ locale: 'en', translations: catalog('en') }));

describe('the fixture catalogs shared with the Rust crate', () => {
    it.each(['en', 'pt', 'pt_BR', 'ru'])('%s contains only valid messages', (locale) => {
        expect(findInvalidMessages(catalog(locale))).toEqual([]);
    });

    it('are formatted like the server formats them', () => {
        expect(english.t('nav.greeting', { name: 'fox' })).toBe('Hello fox, Fox and FOX');
        expect(english.transChoice('files.count', 0)).toBe('No files');
        expect(english.transChoice('files.count', 1)).toBe('1 file');
        expect(english.transChoice('files.count', 1204, { count: '1,204' })).toBe('1,204 files');
        expect(english.t('files.terms', { name: 'Fox' })).toBe('Read the terms of Fox');
        expect(english.__('Saved.')).toBe('Saved.');
    });
});
