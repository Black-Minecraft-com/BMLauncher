import assert from 'node:assert/strict';
import test from 'node:test';
import { barLayout, litCubes, partOf } from './pixelBar.ts';

test('кубики помещаются по ширине и остаток меньше одного кубика', () => {
	for (const dpr of [1, 1.25, 1.5, 2]) {
		for (let width = 60; width < 900; width += 7) {
			const { count, cube, gap } = barLayout(width, 10, dpr);
			const used = count * (cube + gap) - gap;
			assert.ok(used <= width + 0.02 && width - used < cube + gap + 0.02, `${width} при ${dpr}`);
		}
	}
});

test('кубик и зазор занимают целое число точек экрана', () => {
	for (const dpr of [1, 1.25, 1.5, 1.75, 2]) {
		const { cube, gap } = barLayout(333, 10, dpr);
		for (const side of [cube, gap]) assert.ok(Math.abs(side * dpr - Math.round(side * dpr)) < 1e-9);
	}
	assert.equal(barLayout(0, 10, 1).count, 0);
});

test('последний кубик загорается только в самом конце', () => {
	assert.equal(litCubes(0, 20, 'run'), 0);
	assert.equal(litCubes(0.5, 20, 'run'), 10);
	assert.equal(litCubes(0.999, 20, 'run'), 19);
	assert.equal(litCubes(1, 20, 'run'), 20);
	assert.equal(litCubes(null, 20, 'run'), 0);
	assert.equal(litCubes(0.1, 20, 'done'), 20);
	assert.equal(partOf(null), null);
	assert.equal(partOf(40), 0.4);
});
