import assert from 'node:assert/strict';
import { test } from 'node:test';
import { closed, type Solid } from './shade.ts';

const floor: Solid = { from: [-50, -10, -50], to: [50, 0, 50] };
const wall: Solid = { from: [-50, 0, -10], to: [50, 40, 0] };

test('в углу темнее, чем на открытом месте', () => {
	const corner = closed([floor, wall], [0, 0, 0.5], [0, 1, 0], 14);
	const open = closed([floor, wall], [0, 0, 30], [0, 1, 0], 14);
	assert.equal(open, 0);
	assert.ok(corner > 0.3 && corner < 0.8, String(corner));
});

test('стена сама себя не затемняет', () => {
	assert.equal(closed([wall], [0, 20, 0], [0, 0, 1], 14), 0);
});
