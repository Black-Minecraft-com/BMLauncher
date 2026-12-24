import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WING, wingMask, wingMesh } from './wingShape.ts';

const size = WING.wide * WING.high;

test('пустая картинка крыла — своей формы нет', () => {
	assert.equal(wingMesh(new Array(size).fill(false), 1), null);
});

test('у крыла закрыты обе стороны и весь край', () => {
	const full = wingMesh(new Array(size).fill(true), 1)!;
	assert.equal(full.order.length / 6, 2 + (WING.wide + WING.high) * 2);
	const one = new Array(size).fill(false);
	one[5 * WING.wide + 4] = true;
	assert.equal(wingMesh(one, 1)!.order.length / 6, 2 + 4);
});

test('стенки красятся своим пикселем, а не пустотой рядом', () => {
	const one = new Array(size).fill(false);
	one[5 * WING.wide + 4] = true;
	const { uvs } = wingMesh(one, 1)!;
	for (let i = 16; i < uvs.length; i += 2) {
		assert.equal(Math.floor(uvs[i] * 64), WING.left + 4);
		assert.equal(Math.floor((1 - uvs[i + 1]) * 32), WING.top + 5);
	}
});

test('почти прозрачные пиксели крылом не считаются', () => {
	assert.deepEqual(wingMask(new Uint8ClampedArray([1, 2, 3, 0, 1, 2, 3, 10, 1, 2, 3, 255])), [false, false, true]);
});
