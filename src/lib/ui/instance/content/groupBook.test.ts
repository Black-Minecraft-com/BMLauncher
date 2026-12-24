import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { ContentRow } from './contentRow.ts';
import { GroupBook } from './groupBook.ts';

const row = (path: string) => ({ path, key: path, file: path }) as unknown as ContentRow;

test('группа из выделенного забирает файлы из других групп', () => {
	const book = new GroupBook().create('a', 'A', ['mods/1', 'mods/2']).create('b', 'B', ['mods/2', 'mods/3']);
	assert.deepEqual(book.groups[0].paths, ['mods/1']);
	assert.deepEqual(book.groups[1].paths, ['mods/2', 'mods/3']);
	assert.equal(book.groupOf('mods/3')?.name, 'B');
});

test('перенос между группами и в «без группы»', () => {
	let book = new GroupBook().create('a', 'A', ['mods/1']).create('b', 'B', []);
	book = book.assign(['mods/1'], 'b');
	assert.deepEqual(book.groups.map((g) => g.paths), [[], ['mods/1']]);
	book = book.assign(['mods/1'], null);
	assert.equal(book.groupOf('mods/1'), null);
});

test('place ставит перед нужным модом и держит порядок в разделе', () => {
	let book = new GroupBook().create('a', 'A', ['mods/1', 'mods/2', 'mods/3']).create('b', 'B', ['mods/4']);
	book = book.place(['mods/3'], 'a', 'mods/1');
	assert.deepEqual(book.groups[0].paths, ['mods/3', 'mods/1', 'mods/2']);
	book = book.place(['mods/4'], 'a', 'mods/2');
	assert.deepEqual(book.groups.map((g) => g.paths), [['mods/3', 'mods/1', 'mods/4', 'mods/2'], []]);
	book = book.place(['mods/1'], 'b', null);
	assert.deepEqual(book.groups[1].paths, ['mods/1']);
	assert.equal(book.place(['mods/3'], 'a', 'mods/3'), book);
	book = book.place(['mods/1'], null, null);
	assert.equal(book.groupOf('mods/1'), null);
	const sections = book.sections([row('mods/2'), row('mods/3'), row('mods/4')]);
	assert.deepEqual(sections[0].rows.map((r) => r.path), ['mods/3', 'mods/4', 'mods/2']);
});

test('open раскрывает свёрнутую группу', () => {
	const book = new GroupBook().create('a', 'A', []).toggle('a');
	assert.equal(book.open('a').groups[0].collapsed, false);
});

test('переименование, сворачивание, удаление', () => {
	let book = new GroupBook().create('a', 'A', ['mods/1']);
	book = book.rename('a', '  Библиотеки ').toggle('a');
	assert.equal(book.groups[0].name, 'Библиотеки');
	assert.equal(book.groups[0].collapsed, true);
	assert.equal(book.rename('a', '   ').groups[0].name, 'Библиотеки');
	assert.equal(book.remove('a').empty, true);
});

test('разделы: группы по порядку, остальное в конце', () => {
	const book = new GroupBook().create('a', 'A', ['mods/2']);
	const sections = book.sections([row('mods/1'), row('mods/2'), row('mods/3')]);
	assert.deepEqual(sections.map((s) => s.rows.map((r) => r.path)), [['mods/2'], ['mods/1', 'mods/3']]);
	assert.equal(sections[1].group, null);
});

test('prune убирает исчезнувшие файлы только своей папки', () => {
	const book = new GroupBook().create('a', 'A', ['mods/1', 'mods/gone', 'resourcepacks/x']);
	const next = book.prune(new Set(['mods/1']), 'mods/');
	assert.deepEqual(next.groups[0].paths, ['mods/1', 'resourcepacks/x']);
});
