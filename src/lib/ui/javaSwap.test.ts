import assert from 'node:assert/strict';
import { test } from 'node:test';
import { swapKey } from './javaSwap.ts';

test('every swap of Java has its own words', () => {
	const swap = { rowId: 'a', found: 8, used: 21 };
	assert.equal(swapKey({ ...swap, reason: 'old' }), 'javaSwap.old');
	assert.equal(swapKey({ ...swap, reason: 'new' }), 'javaSwap.new');
	assert.equal(swapKey({ ...swap, reason: 'missing', found: null }), 'javaSwap.missing');
	assert.equal(swapKey({ ...swap, reason: 'strange' }), 'javaSwap.broken');
	assert.equal(swapKey({ ...swap, reason: 'old', used: null }), 'javaSwap.any');
});
