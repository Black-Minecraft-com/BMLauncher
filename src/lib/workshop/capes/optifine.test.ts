import assert from 'node:assert/strict';
import { test } from 'node:test';
import { optifineNick, optifineOf, sheetWidth } from './optifine.ts';

test('a cape of OptiFine carries the nick it was bought for', () => {
	assert.equal(optifineNick(optifineOf('Some_One')), 'Some_One');
	assert.equal(optifineOf('Вася'), null);
	assert.equal(optifineNick('optifine:../x'), null);
	assert.equal(optifineNick('ab'.repeat(32)), null);
	assert.equal(optifineNick(null), null);
});

test('its picture is laid on a whole sheet', () => {
	assert.equal(sheetWidth(46, 22), 64);
	assert.equal(sheetWidth(92, 44), 128);
	assert.equal(sheetWidth(64, 32), 64);
});
