import assert from 'node:assert/strict';
import { test } from 'node:test';
import { noteGroups } from './noteGroups.ts';

test('пункты с разделом собираются под заголовками', () => {
	assert.deepEqual(noteGroups(['Модпаки: раз', 'Друзья: два', 'Модпаки: три: четыре']), [
		{ title: 'Модпаки', items: ['раз', 'три: четыре'] },
		{ title: 'Друзья', items: ['два'] }
	]);
});

test('старый список без разделов остаётся как был', () => {
	const old = ['Появилась портативная версия: один файл', 'Кнопка «Ускорить»'];
	assert.deepEqual(noteGroups(old), [{ title: '', items: old }]);
});
