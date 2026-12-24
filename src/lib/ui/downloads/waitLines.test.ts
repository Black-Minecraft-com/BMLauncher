import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ROUND, waitKey, waitLine } from './waitLines.ts';

test('подсказки листаются назад до той же самой строки', () => {
	for (let i = -ROUND * 2; i < ROUND; i++) assert.equal(waitLine(i), waitLine(i + ROUND));
	assert.equal(waitKey(null, 0, -1), waitLine(-1));
});

test('на медленном интернете подсказки тоже видно', () => {
	assert.equal(waitKey('slow', 0, 0), 'wait.slowNet');
	assert.equal(waitKey('slow', 0, 1), waitLine(0));
	assert.equal(waitKey('long', 0, 0), 'wait.longHint');
	assert.equal(waitKey('slow', 0, -1), waitLine(-1));
});
