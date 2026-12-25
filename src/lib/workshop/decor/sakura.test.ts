import assert from 'node:assert/strict';
import { test } from 'node:test';
import { foliage, trunk, WALL } from './sakura.ts';

test('листва не рисует одну и ту же стенку дважды', () => {
	const spots = foliage().getAttribute('position');
	const seen = new Set<string>();
	for (let first = 0; first < spots.count; first += 4) {
		const middle = [0, 0, 0];
		for (let v = first; v < first + 4; v++) [spots.getX(v), spots.getY(v), spots.getZ(v)].forEach((n, i) => (middle[i] += n / 4));
		const key = middle.map((n) => n.toFixed(3)).join();
		assert.ok(!seen.has(key), key);
		seen.add(key);
	}
	assert.ok(seen.size > 100);
});

test('листва не лежит в одной плоскости со стволами', () => {
	const spots = foliage().getAttribute('position');
	const depth = new Set(Array.from({ length: spots.count }, (_, i) => spots.getZ(i).toFixed(3)));
	for (const side of [-1, 1]) assert.ok(!depth.has((WALL.at + (side * trunk.deep) / 2).toFixed(3)));
});
