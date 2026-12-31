import assert from 'node:assert/strict';
import { test } from 'node:test';
import { arrange, landing, shifted } from './arrange.ts';

const same = (x: string) => x;

test('свой порядок держится, новые аккаунты встают в конец', () => {
	assert.deepEqual(arrange(['a', 'b', 'c'], same, ['c', 'a', 'b']), ['c', 'a', 'b']);
	assert.deepEqual(arrange(['new', 'a', 'b', 'newer'], same, ['b', 'a']), ['b', 'a', 'new', 'newer']);
	assert.deepEqual(arrange(['a', 'b'], same, []), ['a', 'b']);
	assert.deepEqual(arrange(['a'], same, ['gone', 'a']), ['a']);
});

test('строка переезжает и не теряется за краем', () => {
	assert.deepEqual(shifted(['a', 'b', 'c'], 0, 2), ['b', 'c', 'a']);
	assert.deepEqual(shifted(['a', 'b', 'c'], 2, 0), ['c', 'a', 'b']);
	assert.deepEqual(shifted(['a', 'b'], 0, -1), ['a', 'b']);
	assert.deepEqual(shifted(['a', 'b'], 1, 2), ['a', 'b']);
});

test('место под мышкой считается по серединам строк, даже при быстром рывке', () => {
	const boxes = [0, 40, 80, 120].map((top) => ({ top, height: 40 }));
	assert.equal(landing(boxes, 0, 30), 0);
	assert.equal(landing(boxes, 0, 65), 1);
	assert.equal(landing(boxes, 0, 900), 3);
	assert.equal(landing(boxes, 3, -50), 0);
	assert.equal(landing(boxes, 2, 55), 1);
	assert.equal(landing([boxes[0], null, boxes[2]], 0, 110), 2);
});
