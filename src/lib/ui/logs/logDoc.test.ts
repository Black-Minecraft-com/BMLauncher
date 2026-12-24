import assert from 'node:assert/strict';
import { test } from 'node:test';
import { DEBUG, ERROR, FATAL, INFO, LAUNCHER, LogDoc, WARN, isShown, shownCount } from './logDoc.ts';

function sample() {
	const doc = new LogDoc();
	doc.append({ text: 'info\nwarn\nerror\ndebug\nlauncher\nfatal', levels: [INFO, WARN, ERROR, DEBUG, LAUNCHER, FATAL].join('') });
	return doc;
}

test('nothing picked shows every line', () => {
	const doc = sample();
	assert.equal(doc.shownText(new Set()), doc.text());
	assert.equal(shownCount(doc.lines.length, doc.counts, new Set()), doc.lines.length);
});

test('picked errors show only errors', () => {
	const doc = sample();
	assert.equal(doc.shownText(new Set(['error'])), 'error\nfatal');
	assert.equal(shownCount(doc.lines.length, doc.counts, new Set(['error'])), doc.counts.error);
	assert.equal(doc.counts.error, 2);
});

test('picked warnings show only warnings', () => {
	const doc = sample();
	assert.equal(doc.shownText(new Set(['warn'])), 'warn');
	assert.equal(shownCount(doc.lines.length, doc.counts, new Set(['warn'])), 1);
});

test('several picked levels show all of them', () => {
	const doc = sample();
	const picked = new Set(['error', 'warn'] as const);
	assert.equal(doc.shownText(picked), 'warn\nerror\nfatal');
	assert.equal(shownCount(doc.lines.length, doc.counts, picked), 3);
});

test('launcher lines hide once a level is picked', () => {
	assert.equal(isShown(LAUNCHER, new Set()), true);
	assert.equal(isShown(LAUNCHER, new Set(['info'])), false);
});
