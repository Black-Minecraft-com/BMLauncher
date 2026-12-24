import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { ASK, bugLink, OUR_GITHUB } from './reportLink.ts';

const form = readFileSync(new URL('../../../../.github/ISSUE_TEMPLATE/1-bug.yml', import.meta.url), 'utf8');

test('the form opens with the facts already filled in', () => {
	const url = new URL(bugLink({ version: '1.2.3', os: 'Windows', log: 'https://mclo.gs/abc', build: '' }));
	assert.equal(url.searchParams.get('template'), '1-bug.yml');
	assert.equal(url.searchParams.get('log'), 'https://mclo.gs/abc');
	assert.equal(url.searchParams.has('build'), false);
	assert.ok(url.href.startsWith(OUR_GITHUB) && ASK.startsWith(OUR_GITHUB));
});

test('every filled field exists in the form', () => {
	const url = new URL(bugLink({ version: '1', os: 'macOS', log: 'l', build: 'b' }));
	for (const id of url.searchParams.keys()) if (id !== 'template') assert.match(form, new RegExp(`^    id: ${id}$`, 'm'));
	for (const os of ['Windows', 'macOS', 'Linux']) assert.ok(form.includes(`- '${os}'`));
});
