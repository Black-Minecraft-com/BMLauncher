import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { LOCALES } from './locales.ts';
import { pickLocale } from './systemLocale.ts';

test('каждый наш язык лаунчер выбирает сам, если на нём система', () => {
	for (const l of LOCALES) {
		assert.equal(pickLocale([l.intl]), l.id);
		assert.equal(pickLocale([l.intl.replace('-', '_'), 'en-US']), l.id);
	}
});

test('соседние варианты языка ведут к нашему', () => {
	const ways: [string, string][] = [
		['ru-KZ', 'ru'], ['kk-Cyrl-KZ', 'kk'], ['kk', 'kk'], ['de-AT', 'de'], ['es-MX', 'es'], ['pt-PT', 'pt'], ['fr-CA', 'fr'], ['nl-BE', 'nl'], ['tt-RU', 'tt'], ['tr-CY', 'tr'], ['ko-KP', 'ko'],
		['zh', 'zh'], ['zh-Hans-CN', 'zh'], ['zh-SG', 'zh'], ['zh-Hant-HK', 'zh-tw'], ['zh-HK', 'zh-tw'], ['zh-Hant', 'zh-tw'],
		['en', 'en'], ['en-CA', 'en'], ['en-IE', 'en-gb'], ['en-NZ', 'en-gb']
	];
	for (const [tag, id] of ways) assert.equal(pickLocale([tag]), id, tag);
});

test('языка у нас нет: сначала следующий из списка человека, потом английский', () => {
	assert.equal(pickLocale(['is-IS', 'de-DE']), 'de');
	assert.equal(pickLocale(['is-IS']), 'en');
	assert.equal(pickLocale([]), 'en');
	assert.equal(pickLocale(['uz-Latn-UZ', 'en-US']), 'ru');
	assert.equal(pickLocale(['tt-RU']), 'tt');
});

test('лаунчер спрашивает язык у системы, а не только у встроенного браузера', () => {
	const code = readFileSync(new URL('./index.svelte.ts', import.meta.url), 'utf8');
	assert.match(code, /'system_languages'/);
});

test('«Ты играл сегодня»: где после «ты» фраза не складывается, она стоит в скобках', () => {
	const WHOLE = ['ru', 'uk', 'be', 'en', 'tr', 'zh', 'zh-Hant', 'ja', 'ko', 'vi'];
	for (const base of new Set(LOCALES.map((l) => l.base))) {
		const words = JSON.parse(readFileSync(new URL(`./messages/${base}.json`, import.meta.url), 'utf8')) as Record<string, string>;
		for (const key of ['home.pixel.continue', 'home.pixel.server']) {
			assert.ok(WHOLE.includes(base) || words[key].endsWith('({when})'), `${base}: ${words[key]}`);
		}
	}
});
