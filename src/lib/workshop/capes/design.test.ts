import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { test } from 'node:test';
import { CELLS, SHEET_HIGH, SHEET_WIDE, WIDE, between, mirrored, pack, painted, plainCape, readCape, rgbOf, sheet, spot, unpack } from './design.ts';
import { PRESETS } from './presets.ts';

const at = (pixels: Uint8ClampedArray, x: number, y: number) => [...pixels.slice((y * SHEET_WIDE + x) * 4, (y * SHEET_WIDE + x) * 4 + 4)];

test('плащ ложится на развёртку игры лицом наружу', () => {
	const cape = painted(painted(plainCape('#102030'), [0], '#ff0000'), [CELLS - 1], '#00ff00');
	const pixels = sheet(cape);
	assert.equal(pixels.length, SHEET_WIDE * SHEET_HIGH * 4);
	assert.deepEqual(at(pixels, 1, 1), [255, 0, 0, 255]);
	assert.deepEqual(at(pixels, 0, 1), [255, 0, 0, 255]);
	assert.deepEqual(at(pixels, 1, 0), [255, 0, 0, 255]);
	assert.deepEqual(at(pixels, 10, 16), [0, 255, 0, 255]);
	assert.deepEqual(at(pixels, 11, 16), [0, 255, 0, 255]);
	assert.deepEqual(at(pixels, 20, 0), [0, 255, 0, 255]);
	assert.deepEqual(at(pixels, 12, 16), [0, 153, 0, 255]);
	assert.equal(at(pixels, 24, 2)[3], 0);
	assert.equal(at(pixels, 40, 10)[3], 255);
	assert.equal(at(pixels, 45, 2)[3], 0);
	assert.equal(at(pixels, 36, 21)[3], 0);
});

test('кисть ведёт сплошную линию, зеркало бьёт в пару', () => {
	assert.deepEqual(between(0, 3), [0, 1, 2, 3]);
	assert.deepEqual(between(0, WIDE * 2 + 2), [0, WIDE + 1, WIDE * 2 + 2]);
	assert.deepEqual(between(5, 5), [5, 5]);
	assert.equal(mirrored(0), WIDE - 1);
	assert.equal(mirrored(mirrored(47)), 47);
});

test('заливка не перетекает через край и чужой цвет', () => {
	const wall = painted(plainCape('#000000'), Array.from({ length: WIDE }, (_, x) => WIDE * 4 + x), '#ffffff');
	assert.equal(spot(wall, 0).length, WIDE * 4);
	assert.equal(spot(wall, WIDE * 4).length, WIDE);
});

test('битый плащ не читается, готовые целы', () => {
	assert.equal(readCape(['#000000']), null);
	assert.equal(readCape(Array(CELLS).fill('red')), null);
	for (const { id, cape } of PRESETS) assert.ok(readCape(cape), id);
	assert.deepEqual(rgbOf('#0a141e'), [10, 20, 30]);
});

test('лаунчер и мод рисуют один и тот же плащ', () => {
	const cape = Array.from({ length: CELLS }, (_, i) => `#${((i * 7919 + 4242) % 0xffffff).toString(16).padStart(6, '0')}`);
	assert.match(pack(cape), /^[0-9a-f]{960}$/);
	assert.deepEqual(unpack(pack(cape)), cape);
	assert.equal(unpack('zz'), null);
	assert.equal(createHash('sha256').update(sheet(cape)).digest('hex'), '6173fcf343e62a3b62d2a1c6f56cdb913ca796f86a42a0f91b81391bc1ed0663');
});

test('крыло элитр тонкое: один лист и узкий край без дыр', () => {
	const art = sheet(plainCape('#ffffff'));
	const solid = (x: number, y: number) => art[(y * 64 + 22 + x) * 4 + 3] === 255;
	for (let y = 2; y < 22; y++) {
		for (let x = 1; x < 13; x++) assert.ok(!solid(x, y), `${x}:${y}`);
		assert.equal(solid(0, y), solid(23, y));
		assert.equal(solid(13, y), solid(14, y));
	}
	for (let col = 0; col < WIDE; col++) {
		assert.equal(solid(11 - col, 0), solid(14 + col, 2));
		assert.equal(solid(21 - col, 0), solid(14 + col, 21));
		assert.ok(!solid(11 - col, 1) && !solid(21 - col, 1));
	}
});
