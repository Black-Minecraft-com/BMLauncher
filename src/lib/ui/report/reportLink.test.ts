import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { bugLink, COSMETICS, formLink, FORMS, languageLink, OUR_GITHUB, SECURITY } from './reportLink.ts';

const form = readFileSync(new URL('../../../../.github/ISSUE_TEMPLATE/1-bug.yml', import.meta.url), 'utf8');

test('the form opens with the facts already filled in', () => {
	const url = new URL(bugLink({ version: '1.2.3', os: 'Windows', log: 'https://mclo.gs/abc', build: '' }));
	assert.equal(url.searchParams.get('template'), '1-bug.yml');
	assert.equal(url.searchParams.get('log'), 'https://mclo.gs/abc');
	assert.equal(url.searchParams.has('build'), false);
	for (const link of [url.href, COSMETICS, SECURITY]) assert.ok(link.startsWith(OUR_GITHUB));
});

test('every card opens a form that exists', () => {
	for (const form of Object.keys(FORMS) as (keyof typeof FORMS)[]) {
		const file = new URL(formLink(form)).searchParams.get('template');
		assert.ok(existsSync(new URL(`../../../../.github/ISSUE_TEMPLATE/${file}`, import.meta.url)), form);
	}
});

test('a missing language is named in the form, a known one is not', () => {
	const form = readFileSync(new URL('../../../../.github/ISSUE_TEMPLATE/5-language.yml', import.meta.url), 'utf8');
	assert.match(form, /^    id: language$/m);
	const asked = (tags: string[]) => new URL(languageLink(tags, ['ru', 'en'])).searchParams.get('language');
	assert.equal(asked(['tr-TR', 'en-US']), 'Turkish');
	assert.equal(asked(['ru-RU', 'en']), null);
	assert.equal(asked([]), null);
});

test('every filled field exists in the form', () => {
	const url = new URL(bugLink({ version: '1', os: 'macOS', log: 'l', build: 'b' }));
	for (const id of url.searchParams.keys()) if (id !== 'template') assert.match(form, new RegExp(`^    id: ${id}$`, 'm'));
	for (const os of ['Windows', 'macOS', 'Linux']) assert.ok(form.includes(`- '${os}'`));
});
