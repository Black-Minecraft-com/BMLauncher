import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ContentFilter, ContentRowBuilder, ContentSorter } from './contentRow.ts';

const item = (path: string, title: string, update: string | null) =>
	({
		path,
		fileName: path.split('/').pop(),
		kind: 'mod',
		world: null,
		enabled: true,
		projectId: 'p',
		projectType: 'mod',
		slug: 's',
		title,
		iconUrl: 'u',
		health: 'fine',
		current: { id: '1', number: '1.0', name: '', published: '', channel: '' },
		frozen: false,
		update: update ? { id: '2', number: update, name: '', published: '', channel: '' } : null
	}) as never;

const files = [
	{ file: 'a.jar', name: 'a', enabled: true, size: 3000, modified: 10 },
	{ file: 'b.jar', name: 'b', enabled: false, size: 100, modified: null },
	{ file: 'c.jar', name: 'c', enabled: true, size: 2000, modified: 30 }
];

test('строки берут название и версию из отчёта обновлений', () => {
	const rows = ContentRowBuilder.fromFiles('mod', files, [item('mods/a.jar', 'Alpha', '2.0')]);
	assert.equal(rows[0].name, 'Alpha');
	assert.equal(rows[0].version, '1.0');
	assert.equal(rows[0].update, '2.0');
	assert.equal(rows[1].name, 'b');
	assert.equal(rows[1].projectId, null);
});

test('сортировка: файлы без даты внизу', () => {
	const rows = ContentRowBuilder.fromFiles('mod', files, []);
	assert.deepEqual(ContentSorter.sort(rows, 'modified', 'desc').map((r) => r.file), ['c.jar', 'a.jar', 'b.jar']);
	assert.deepEqual(ContentSorter.sort(rows, 'size', 'asc').map((r) => r.file), ['b.jar', 'c.jar', 'a.jar']);
	assert.deepEqual(ContentSorter.sort(rows, 'name', 'desc').map((r) => r.file), ['c.jar', 'b.jar', 'a.jar']);
});

test('фильтры: обновления, выключенные, поиск', () => {
	const rows = ContentRowBuilder.fromFiles('mod', files, [item('mods/a.jar', 'Alpha', '2.0')]);
	const base = { updates: false, disabled: false, query: '' };
	assert.deepEqual(ContentFilter.apply(rows, { ...base, updates: true }).map((r) => r.file), ['a.jar']);
	assert.deepEqual(ContentFilter.apply(rows, { ...base, disabled: true }).map((r) => r.file), ['b.jar']);
	assert.deepEqual(ContentFilter.apply(rows, { ...base, query: 'alp' }).map((r) => r.file), ['a.jar']);
});

test('rows with an update come first in any order', () => {
	const files = ['a.jar', 'b.jar', 'c.jar'].map((file, i) => ({ file, name: file, enabled: true, size: i, modified: i }));
	const rows = ContentRowBuilder.fromFiles('mod', files, [item('mods/c.jar', 'c', '2.0')]);
	assert.deepEqual(ContentSorter.sort(rows, 'name', 'asc').map((r) => r.file), ['c.jar', 'a.jar', 'b.jar']);
	assert.deepEqual(ContentSorter.sort(rows, 'size', 'desc').map((r) => r.file), ['c.jar', 'b.jar', 'a.jar']);
});

test('мод лаунчера помечен и стоит сразу после обновлений', () => {
	const list = [...files, { file: 'bm-cosmetics-0.10.12-fabric.jar', name: 'bm', enabled: true, size: 1, modified: 1 }];
	const rows = ContentRowBuilder.fromFiles('mod', list, [item('mods/c.jar', 'Charlie', '2.0')]);
	const sorted = ContentSorter.sort(rows, 'name', 'asc');
	assert.deepEqual(sorted.slice(0, 2).map((r) => r.file), ['c.jar', 'bm-cosmetics-0.10.12-fabric.jar']);
	assert.equal(sorted[1].ours, true);
	assert.equal(ContentRowBuilder.fromFiles('resourcepack', list, []).some((r) => r.ours), false);
});

test('ссылка ведёт на тот сайт, где файл узнали', () => {
	const modrinth = item('mods/a.jar', 'Alpha', null) as unknown as Record<string, unknown>;
	assert.equal(ContentRowBuilder.linkOf(modrinth as never), 'https://modrinth.com/mod/s');
	assert.equal(ContentRowBuilder.linkOf({ ...modrinth, projectId: 'cf:7' } as never), 'https://www.curseforge.com/minecraft/mc-mods/s');
	assert.equal(ContentRowBuilder.linkOf({ ...modrinth, projectId: 'cf:7', projectType: 'shader' } as never), 'https://www.curseforge.com/minecraft/shaders/s');
});
