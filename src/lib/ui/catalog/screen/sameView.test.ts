import assert from 'node:assert/strict';
import { test } from 'node:test';
import { sameView } from './sameView.ts';

test('кнопка «Из каталога модпаков» сильнее прошлого вида каталога', () => {
	assert.equal(sameView('mod', 'modpack'), false);
	assert.equal(sameView('modpack', 'modpack'), true);
});

test('без просьбы каталог открывается там, где его оставили', () => {
	assert.equal(sameView('shader', null), true);
});
