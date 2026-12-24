import assert from 'node:assert/strict';
import { test } from 'node:test';
import { arrive, change, close, forget, installTrouble, NO_TROUBLES, rowTrouble, shownTrouble, troubleOf } from './troubleBook.ts';

const crash = (row: string) => rowTrouble(row, { refusal: row });

test('несколько поломок подряд дают одно окно с последней', () => {
	const book = arrive(arrive(NO_TROUBLES, crash('a'), null), crash('b'), null);
	assert.equal(shownTrouble(book)?.rowId, 'b');
	assert.equal(book.list.length, 2);
	assert.equal(arrive(book, crash('b'), null).list.length, 2);
});

test('чужая поломка не перебивает починку', () => {
	const book = arrive(NO_TROUBLES, crash('a'), null);
	assert.equal(arrive(book, crash('b'), 'row:a').shown, 'row:a');
	assert.equal(arrive(book, rowTrouble('a', { refusal: 'снова' }), 'row:a').list[0].refusal, 'снова');
	assert.equal(arrive(close(book), crash('b'), 'row:a').shown, 'row:b');
});

test('после закрытия у сборки остаётся след', () => {
	const book = close(arrive(NO_TROUBLES, crash('a'), null));
	assert.equal(book.shown, null);
	assert.ok(troubleOf(book, 'a'));
});

test('починенное и сбой установки следа не оставляют', () => {
	const mended = change(arrive(NO_TROUBLES, crash('a'), null), 'row:a', { done: 'готово' });
	assert.equal(close(mended).list.length, 0);
	assert.equal(close(arrive(NO_TROUBLES, installTrouble('нет сети', null), null)).list.length, 0);
});

test('запуск игры закрывает только её окно', () => {
	const book = arrive(arrive(NO_TROUBLES, crash('a'), null), crash('b'), null);
	assert.equal(forget(book, 'row:a').shown, 'row:b');
	assert.equal(forget(book, 'row:b').shown, null);
});
