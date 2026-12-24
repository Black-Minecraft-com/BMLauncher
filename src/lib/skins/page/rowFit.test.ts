import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fitsOneRow } from './rowFit.ts';

const four = [40, 40, 40, 40];
const three = [40, 40, 40];

test('широкое место: две группы в одной строке, палочка нужна', () => {
	assert.equal(fitsOneRow(400, four, three), true);
});

test('узкое место: группы друг под другом, палочки нет', () => {
	assert.equal(fitsOneRow(300, four, three), false);
});

test('без кнопки плаща места хватает раньше', () => {
	assert.equal(fitsOneRow(320, four, three), false);
	assert.equal(fitsOneRow(320, four, [40, 40]), true);
});
