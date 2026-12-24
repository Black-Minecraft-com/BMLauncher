import assert from 'node:assert/strict';
import { test } from 'node:test';
import { keptInPlace, NAME_MOST, newName } from './skinName.ts';

test('пустое или прежнее имя ничего не меняет', () => {
	assert.equal(newName('   ', 'Рыцарь'), null);
	assert.equal(newName(' Рыцарь ', 'Рыцарь'), null);
});

test('новое имя без лишних пробелов и не длиннее предела', () => {
	assert.equal(newName('  Мой   рыцарь ', 'Рыцарь'), 'Мой рыцарь');
	assert.equal(newName('я'.repeat(99), 'Рыцарь')?.length, NAME_MOST);
});

test('после переименования скин остаётся на своём месте', () => {
	const list = [{ id: 'a', name: '1' }, { id: 'b', name: '2' }];
	assert.deepEqual(keptInPlace(list, { id: 'a', name: '3' }), [{ id: 'a', name: '3' }, { id: 'b', name: '2' }]);
	assert.deepEqual(keptInPlace(list, { id: 'c', name: '3' }).map((x) => x.id), ['a', 'b', 'c']);
});
