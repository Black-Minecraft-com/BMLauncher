import assert from 'node:assert/strict';
import test from 'node:test';
import { afterLaunch, mainBuild, type MainBuild } from './mainBuild.ts';

const known = (rowId: string) => rowId !== 'удалённая';
const before: MainBuild = { launching: null, link: 'старая', chosen: 'старая', kept: 'старая', last: 'старая' };

test('запущенная сборка остаётся на главной, когда запуск закончился', () => {
	const running = afterLaunch({ ...before, launching: 'новая' }, 'новая');
	assert.equal(mainBuild(running, known)?.rowId, 'новая');
	assert.equal(mainBuild({ ...running, launching: null }, known)?.rowId, 'новая');
});

test('после запуска можно выбрать другую сборку', () => {
	const after = afterLaunch(before, 'новая');
	assert.deepEqual(mainBuild({ ...after, chosen: 'другая' }, known), { rowId: 'другая', from: 'chosen' });
});

test('удалённая сборка уступает место той, в которую играли', () => {
	const state = { ...before, link: null, chosen: null, kept: 'удалённая', last: 'последняя' };
	assert.deepEqual(mainBuild(state, known), { rowId: 'последняя', from: 'last' });
	assert.equal(mainBuild({ ...state, last: null }, known), null);
});
