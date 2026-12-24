import { describe, expect, it } from 'vitest';
import {
    type Messages,
    createTranslator,
    findInvalidMessages,
    formatRich,
    formatText,
    languageTag,
} from './index.js';

const mark = (tag: string, chunks: Array<string>) => `[${tag}:${chunks.join('')}]`;

describe('formatText', () => {
    it('fills placeholders in the capitals they are written in', () => {
        expect(formatText('en', ':name :Name :NAME', { name: 'ann' })).toBe('ann Ann ANN');
    });

    it('prefers the exact name and leaves unknown placeholders', () => {
        expect(formatText('en', ':Name at 10:30 :missing', { name: 'a', Name: 'b' })).toBe('b at 10:30 :missing');
    });

    it('keeps the content of tags and does not read tags in values', () => {
        expect(formatText('en', '<t1>:value</t1>', { value: '<b>x</b>' })).toBe('<b>x</b>');
    });

    it('picks a plural form by the count', () => {
        const message = { '=0': 'none', one: ':count file', other: ':count files' };

        expect(formatText('en', message, { count: 0 })).toBe('none');
        expect(formatText('en', message, { count: 1 })).toBe('1 file');
        expect(formatText('en', message, { count: '2' })).toBe('2 files');
        expect(formatText('en', message)).toBe(':count files');
    });

    it('follows the rules of the language the forms came from', () => {
        const forms = { one: 'one', other: 'other' };

        expect(formatText('fr', forms, { count: 0 })).toBe('one');
        expect(formatText('fr', { ...forms, locale: 'en' }, { count: 0 })).toBe('other');
    });

    it('takes a form by another category and falls back to other', () => {
        expect(formatText('ru', { few: 'few', other: 'other' }, { count: 3 })).toBe('few');
        expect(formatText('ru', { few: 'few', other: 'other' }, { count: 5 })).toBe('other');
        expect(formatText('not a locale', { one: 'one', other: 'other' }, { count: 1 })).toBe('other');
        expect(formatText('not a locale', { one: 'one', other: 'other' }, { count: 1 })).toBe('other');
    });
});

describe('formatRich', () => {
    it('renders nested tags', () => {
        expect(formatRich('en', 'a <t1>b <t2>c</t2></t1> d', {}, mark).join('')).toBe('a [t1:b [t2:c]] d');
    });

    it('spreads a handler that returns several chunks', () => {
        expect(formatRich<number>('en', '<t1>x</t1>', {}, () => [1, 2])).toEqual([1, 2]);
    });

    it.each(['<t1>open', 'close</t1>', '<t1><t2></t1></t2>'])('returns %s as text', (message) => {
        expect(formatRich('en', message, {}, mark)).toEqual([message]);
    });
});

describe('createTranslator', () => {
    const translations: Messages = { 'nav.home': 'Home', days: { one: ':count day', other: ':count days' } };
    const translator = createTranslator(() => ({ locale: 'pt_BR', translations }));

    it('looks a key up as a whole', () => {
        expect(translator.t('nav.home')).toBe('Home');
        expect(translator.trans('nav.home')).toBe('Home');
        expect(translator.message('nav')).toBeUndefined();
        expect(translator.message('toString')).toBeUndefined();
    });

    it('formats a key without a message as the message', () => {
        expect(translator.t('Hello :name', { name: 'Fox' })).toBe('Hello Fox');
        expect(translator.transChoice(':count things', 2)).toBe('2 things');
    });

    it('translates plurals', () => {
        expect(translator.transChoice('days', 1)).toBe('1 day');
        expect(translator.transChoice('days', 5)).toBe('5 days');
    });

    it('knows its locale', () => {
        expect(translator.locale()).toBe('pt_BR');
        expect(translator.tag()).toBe('pt-BR');
        expect(languageTag('zh_Hant_TW')).toBe('zh-Hant-TW');
    });
});

describe('findInvalidMessages', () => {
    it('accepts valid messages', () => {
        expect(findInvalidMessages({ a: '<t1>x</t1>', b: { '=0': '', other: 'y', locale: 'en' } })).toEqual([]);
    });

    it('reports what is broken', () => {
        expect(
            findInvalidMessages({
                tags: '<t1>',
                number: 1,
                none: null,
                empty: { one: 'x' },
                form: { sometimes: 'x', other: '<t1>' },
                type: { other: 2 },
            }),
        ).toEqual([
            'tags: tags do not pair up',
            'number: not a string or a plural',
            'none: not a string or a plural',
            'empty: a plural without other',
            'form: unknown plural form sometimes',
            'form: broken plural form other',
            'type: broken plural form other',
        ]);
    });
});
