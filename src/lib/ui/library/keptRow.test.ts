import assert from 'node:assert/strict';
import test from 'node:test';
import { keptBy, pickedRows } from './keptRow.ts';

const row = (rowId: string, isFavorite = false, locked = false) => ({ rowId, isFavorite, locked });

test('избранная и сборка под замком не попадают в удаление, даже если их выбрали', () => {
	const shown = [row('a'), row('b', true), row('c', false, true), row('d', true, true), row('e')];
	assert.deepEqual(shown.map(keptBy), [null, 'favorite', 'locked', 'favorite', null]);
	assert.deepEqual(pickedRows(shown, new Set(['a', 'b', 'c', 'd'])).map((r) => r.rowId), ['a']);
});

test('спрятанная фильтром сборка не удаляется', () => {
	assert.deepEqual(pickedRows([row('a')], new Set(['a', 'hidden'])).map((r) => r.rowId), ['a']);
});
