import { test } from 'node:test';
import assert from 'node:assert/strict';
import { overMacClose } from './macClose.ts';

test('красная кнопка на Маке — в левом верхнем углу', () => {
	assert.equal(overMacClose(21, 24), true);
});

test('соседние кнопки и остальное окно не считаются', () => {
	assert.equal(overMacClose(41, 24), false);
	assert.equal(overMacClose(61, 24), false);
	assert.equal(overMacClose(21, 80), false);
	assert.equal(overMacClose(1600, 24), false);
});
