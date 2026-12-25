import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { Painting } from './api.ts';
import { cropOf, giveCommand, newShot, placesFor, readWork, shoved } from './design.ts';

const SRC = 'data:image/png;base64,AAAA';
const painting = (id: string, wide: number, high: number): Painting => ({ id, name: id, wide, high, art: '' });

test('картинка режется по форме картины и не вылезает за края', () => {
	assert.deepEqual(cropOf(400, 200, 1, { zoom: 1, x: 0.5, y: 0.5 }), { x: 100, y: 0, wide: 200, high: 200 });
	assert.deepEqual(cropOf(200, 400, 2, { zoom: 2, x: 1, y: 0 }), { x: 100, y: 0, wide: 100, high: 50 });
});

test('картинку можно тащить, но только до края', () => {
	const shot = newShot(SRC, 2);
	assert.equal(shoved(shot, 1, 0.25, 0).x, 0.25);
	assert.equal(shoved(shot, 1, 5, 5).x, 0);
	assert.equal(shoved(shot, 1, 0, 5).y, 0.5);
});

test('несколько картинок сами находят подходящие картины', () => {
	const all = [painting('kebab', 1, 1), painting('pool', 2, 1), painting('graham', 1, 2), painting('skeleton', 4, 3)];
	assert.deepEqual(placesFor([2, 0.5, 1.33], all, new Set(), null), ['pool', 'graham', 'skeleton']);
	assert.deepEqual(placesFor([2, 2], all, new Set(['pool']), 'kebab'), ['kebab', 'skeleton']);
	assert.deepEqual(placesFor([1, 1], [all[0]], new Set(), null), ['kebab']);
});

test('команда выдаёт именно эту картину', () => {
	assert.equal(giveCommand('1.18.2', 'kebab'), null);
	assert.equal(giveCommand('1.20.1', 'kebab'), '/give @s painting{EntityTag:{variant:"minecraft:kebab"}}');
	assert.equal(giveCommand('1.21.4', 'kebab'), '/give @s painting[entity_data={id:"minecraft:painting",variant:"minecraft:kebab"}]');
	assert.equal(giveCommand('1.21.11', 'kebab'), '/give @s painting[painting/variant="kebab"]');
	assert.equal(giveCommand('26.3', 'kebab'), '/give @s painting[painting/variant="kebab"]');
});

test('испорченная полка не ломает мастерскую', () => {
	assert.deepEqual(readWork(null).totem, { look: 'doll', suit: null });
	const work = readWork([{ totem: { look: 'flat', suit: { url: 'https://x', variant: 'slim' } }, pictures: { kebab: { src: SRC, zoom: 99, cells: 7 }, '../x': { src: SRC }, pool: { src: 5 } } }]);
	assert.deepEqual(Object.keys(work.pictures), ['kebab']);
	assert.equal(work.pictures.kebab.zoom, 5);
	assert.equal(work.pictures.kebab.cells, 32);
	assert.deepEqual(work.totem, { look: 'flat', suit: null });
});
