import assert from 'node:assert/strict';
import { test } from 'node:test';
import { dollModel } from './doll.ts';

const FACES = ['north', 'south', 'east', 'west', 'up', 'down'] as const;

test('фигурка влезает в пределы модели игры и стоит посередине', () => {
	for (const slim of [false, true]) {
		const { elements } = dollModel(slim);
		assert.equal(elements.length, 12);
		for (const { from, to } of elements) for (const n of [...from, ...to]) assert.ok(n >= -16 && n <= 32);
		const low = Math.min(...elements.map((e) => e.from[0]));
		const high = Math.max(...elements.map((e) => e.to[0]));
		assert.equal(low + high, 16);
	}
});

test('лицо смотрит на игрока, а куски скина той же формы, что и бруски', () => {
	const [head] = dollModel(false).elements;
	assert.deepEqual(head.faces.south.uv, [2, 2, 4, 4]);
	for (const slim of [false, true]) {
		for (const { from, to, faces } of dollModel(slim).elements.slice(0, 6)) {
			const [w, h, d] = [0, 1, 2].map((a) => (to[a] - from[a]) * 2);
			const shape = { north: [w, h], south: [w, h], east: [d, h], west: [d, h], up: [w, d], down: [w, d] };
			for (const side of FACES) {
				const [a, b, c, e] = faces[side].uv;
				assert.deepEqual([Math.abs(c - a) * 4, Math.abs(e - b) * 4], shape[side]);
				for (const n of [a, b, c, e]) assert.ok(n >= 0 && n <= 16);
			}
		}
	}
});

test('у фигурки нет двух поверхностей в одной плоскости', () => {
	for (const slim of [false, true]) {
		const all = dollModel(slim).elements;
		all.forEach((a, i) =>
			all.slice(i + 1).forEach((b, j) => {
				for (const axis of [0, 1, 2]) {
					const crossed = [0, 1, 2].filter((o) => o !== axis).every((o) => Math.min(a.to[o], b.to[o]) - Math.max(a.from[o], b.from[o]) > 0.001);
					if (!crossed) continue;
					for (const side of ['from', 'to'] as const) assert.ok(Math.abs(a[side][axis] - b[side][axis]) > 0.03, `${i} и ${i + 1 + j}, ось ${axis}, ${side}, slim ${slim}`);
				}
			})
		);
	}
});
