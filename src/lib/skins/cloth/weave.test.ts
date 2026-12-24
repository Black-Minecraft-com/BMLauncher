import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BoxGeometry } from 'three';
import { Hang } from './hang.ts';
import { Drape, weave } from './weave.ts';

test('рисунок плаща на мягком полотне лежит там же, где на жёстком', () => {
	const stiff = new BoxGeometry(10, 16, 1);
	const cloth = weave(stiff);
	const seen = new Set<string>();
	for (let i = 0; i < cloth.attributes.uv.count; i++) {
		const p = cloth.attributes.position;
		seen.add([p.getX(i), p.getY(i), p.getZ(i), cloth.attributes.uv.getX(i).toFixed(5), cloth.attributes.uv.getY(i).toFixed(5)].join());
	}
	const p = stiff.attributes.position;
	const uv = stiff.attributes.uv;
	for (let i = 0; i < uv.count; i++) assert.ok(seen.has([p.getX(i), p.getY(i), p.getZ(i), uv.getX(i).toFixed(5), uv.getY(i).toFixed(5)].join()));
});

test('в покое низ ближе к телу, чем у жёсткого плаща, а верх на месте', () => {
	const cloth = weave(new BoxGeometry(10, 16, 1));
	const rest = Float32Array.from(cloth.attributes.position.array);
	const hang = new Hang();
	for (let i = 0; i < 180; i++) hang.advance(1 / 60, { root: 0.4, lean: 0, rise: 0, spin: 0 });
	new Drape(cloth).shape(hang);
	const now = cloth.attributes.position;
	for (let i = 0; i < now.count; i++) {
		if (rest[i * 3 + 1] === 8) assert.ok(Math.abs(now.getZ(i) - rest[i * 3 + 2]) < 1e-5);
		if (rest[i * 3 + 1] === -8 && rest[i * 3 + 2] < 0) assert.ok(now.getZ(i) < -0.9);
	}
});
