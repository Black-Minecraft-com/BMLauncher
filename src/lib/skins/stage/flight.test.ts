import assert from 'node:assert/strict';
import test from 'node:test';
import { flight } from './flight.ts';

test('в начале полёта персонаж стоит ровно там, откуда ушёл', () => {
	const from = { x: 100, y: 700, height: 290 };
	const to = { x: 420, y: 640, height: 480 };
	const { x, y, scale } = flight(from, to);
	const head = to.y - to.height;
	assert.equal(to.x + x, from.x);
	assert.equal(to.y + y, from.y);
	assert.ok(Math.abs(to.y + y + (head - to.y) * scale - (from.y - from.height)) < 1e-9);
});
