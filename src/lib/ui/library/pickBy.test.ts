import assert from 'node:assert/strict';
import test from 'node:test';
import { pickBy } from './pickBy.ts';

test('у одной сборки картинка всегда одна и та же', () => {
	const a = pickBy('1.19');
	const b = pickBy('1.19');
	assert.deepEqual([a(12), a(48)], [b(12), b(48)]);
});

test('у разных сборок картинки разные', () => {
	const seen = new Set(Array.from({ length: 60 }, (_, i) => pickBy(`1.${i}`)).map((pick) => `${pick(12)}:${pick(48)}`));
	assert.ok(seen.size > 45);
});
