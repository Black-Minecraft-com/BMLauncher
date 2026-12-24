import assert from 'node:assert/strict';
import { test } from 'node:test';
import { History } from './history.ts';

function filled() {
	const h = new History<string, string>();
	h.push('0', 'кисть');
	h.push('1', 'заливка');
	h.push('2', 'ластик');
	return h;
}

test('лента показывает все шаги по порядку, где бы мы ни стояли', () => {
	const h = filled();
	const all = [
		{ state: '0', note: null, at: 0 },
		{ state: '1', note: 'кисть', at: 1 },
		{ state: '2', note: 'заливка', at: 2 },
		{ state: '3', note: 'ластик', at: 3 }
	];
	assert.deepEqual(h.timeline('3'), all);
	assert.equal(h.jump(1, '3'), '1');
	assert.equal(h.at, 1);
	assert.deepEqual(h.timeline('1'), all);
});

test('прыжок назад и вперёд возвращает тот же рисунок', () => {
	const h = filled();
	assert.equal(h.jump(0, '3'), '0');
	assert.equal(h.jump(3, '0'), '3');
	assert.equal(h.jump(3, '3'), null);
	assert.equal(h.canRedo, false);
});

test('новый шаг после отката убирает то, что было дальше', () => {
	const h = filled();
	h.jump(1, '3');
	h.push('1', 'пятно');
	assert.deepEqual(
		h.timeline('new').map((m) => m.state),
		['0', '1', 'new']
	);
});
