import assert from 'node:assert/strict';
import { test } from 'node:test';
import { trayLabels } from './trayLabels.ts';

const labels = (rows: [string, string][]) => trayLabels(rows, (r) => r[0], (r) => r[1]);

test('разные названия остаются как есть', () => {
	assert.deepEqual(labels([['Fabric 26.3', '5 ч'], ['Fabric 26.1.1', '2 ч']]), ['Fabric 26.3', 'Fabric 26.1.1']);
});

test('у одинаковых видно, чем они отличаются', () => {
	assert.deepEqual(labels([['Fabric 26.1.1', '5 ч'], ['Fabric 26.3', '1 ч'], ['Fabric 26.1.1', '2 ч']]), ['Fabric 26.1.1 · 5 ч', 'Fabric 26.3', 'Fabric 26.1.1 · 2 ч']);
});

test('совсем одинаковые получают номера', () => {
	assert.deepEqual(labels([['Fabric', '5 ч'], ['Fabric', '5 ч']]), ['Fabric · 5 ч (1)', 'Fabric · 5 ч (2)']);
});

test('длинное название не съедает отличие', () => {
	const long = 'Очень длинное название сборки, которое не влезет в меню';
	const made = labels([[long, '5 ч'], [long, '2 ч']]);
	assert.ok(made[0].endsWith(' · 5 ч') && made[1].endsWith(' · 2 ч'));
	assert.ok(made.every((label) => [...label].length <= 48));
});
