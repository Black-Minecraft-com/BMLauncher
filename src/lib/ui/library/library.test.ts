import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LibraryFilterSet } from './libraryFilters.ts';
import { LibraryGrouping } from './libraryGrouping.ts';
import { LibraryOrder } from './libraryOrder.ts';
import type { RowFacts, SortableRow } from './libraryTypes.ts';

type Row = SortableRow & { facts: RowFacts };

function row(id: string, facts: Partial<RowFacts>, extra: Partial<SortableRow> = {}): Row {
	return {
		rowId: id,
		isFavorite: false,
		lastPlayed: null,
		totalSeconds: 0,
		createdAt: null,
		modifiedAt: null,
		facts: { name: id, loader: null, game: '1.20.1', ...facts },
		...extra
	};
}

const factsOf = (r: Row) => r.facts;
const order = new LibraryOrder<Row>(factsOf);
const ids = (rows: Row[]) => rows.map((r) => r.rowId);

test('сортировка по имени в обе стороны', () => {
	const rows = [row('b', {}), row('a', {}), row('c', {})];
	assert.deepEqual(ids(order.sort(rows, 'name', 'asc')), ['a', 'b', 'c']);
	assert.deepEqual(ids(order.sort(rows, 'name', 'desc')), ['c', 'b', 'a']);
});

test('сборки без запуска всегда внизу', () => {
	const rows = [row('never', {}), row('old', {}, { lastPlayed: 10 }), row('new', {}, { lastPlayed: 99 })];
	assert.deepEqual(ids(order.sort(rows, 'lastPlayed', 'desc')), ['new', 'old', 'never']);
	assert.deepEqual(ids(order.sort(rows, 'lastPlayed', 'asc')), ['old', 'new', 'never']);
});

test('версии игры сравниваются по числам, не по буквам', () => {
	const rows = [row('a', { game: '1.9' }), row('b', { game: '1.20.1' }), row('c', { game: '1.12.2' })];
	assert.deepEqual(ids(order.sort(rows, 'game', 'desc')), ['b', 'c', 'a']);
});

test('часы и даты создания', () => {
	const rows = [row('a', {}, { totalSeconds: 60, createdAt: 5 }), row('b', {}, { totalSeconds: 7200, createdAt: 1 })];
	assert.deepEqual(ids(order.sort(rows, 'hours', 'desc')), ['b', 'a']);
	assert.deepEqual(ids(order.sort(rows, 'created', 'asc')), ['b', 'a']);
});

test('загрузчик: без загрузчика в конце', () => {
	const rows = [row('v', {}), row('f', { loader: 'Fabric' }), row('q', { loader: 'Quilt' })];
	assert.deepEqual(ids(order.sort(rows, 'loader', 'asc')), ['f', 'q', 'v']);
});

const grouping = new LibraryGrouping<Row>(factsOf, () => ({ vanilla: 'Vanilla', uncategorized: 'None' }));

test('группировка по версии игры: новые версии первыми', () => {
	const rows = [row('a', { game: '1.8.9' }), row('b', { game: '1.21' }), row('c', { game: '1.8.9' })];
	const groups = grouping.group(rows, 'game', []);
	assert.deepEqual(groups.map((g) => g.key), ['1.21', '1.8.9']);
	assert.deepEqual(ids(groups[1].rows), ['a', 'c']);
});

test('группировка по категориям: остальные в «без категории»', () => {
	const rows = [row('a', {}), row('b', {}), row('c', {})];
	const groups = grouping.group(rows, 'category', [{ categoryId: 'g1', label: 'Друзья', emoji: null, rowIds: ['b'] }]);
	assert.deepEqual(groups.map((g) => g.label), ['Друзья', 'None']);
	assert.deepEqual(ids(groups[1].rows), ['a', 'c']);
});

test('без групп — один общий список', () => {
	const groups = grouping.group([row('a', {})], 'none', []);
	assert.equal(groups.length, 1);
	assert.equal(groups[0].label, '');
});

test('фильтры: одного вида — «или», разных видов — «и»', () => {
	const rows = [
		row('a', { loader: 'Fabric', game: '1.20.1' }, { isFavorite: true }),
		row('b', { loader: 'Forge', game: '1.20.1' }),
		row('c', { loader: 'Fabric', game: '1.21' })
	];
	const apply = (set: LibraryFilterSet) => ids(set.apply(rows, factsOf, [], 'Vanilla'));
	const fabricOrForge = new LibraryFilterSet().with({ kind: 'loader', value: 'Fabric' }).with({ kind: 'loader', value: 'Forge' });
	assert.deepEqual(apply(fabricOrForge), ['a', 'b', 'c']);
	assert.deepEqual(apply(fabricOrForge.with({ kind: 'game', value: '1.21' })), ['c']);
	assert.deepEqual(apply(new LibraryFilterSet().with({ kind: 'favorites' })), ['a']);
});

test('фильтр по категории и снятие фильтра', () => {
	const rows = [row('a', {}), row('b', {})];
	const cats = [{ categoryId: 'g1', label: 'X', emoji: null, rowIds: ['b'] }];
	const set = new LibraryFilterSet().with({ kind: 'category', value: 'g1' });
	assert.deepEqual(ids(set.apply(rows, factsOf, cats, 'Vanilla')), ['b']);
	assert.equal(set.toggled({ kind: 'category', value: 'g1' }).empty, true);
});

test('фильтр предлагает только то, что даст хотя бы одну сборку', () => {
	const rows = [row('a', { loader: 'Fabric', game: '26.3' }), row('b', { loader: 'NeoForge', game: '1.21.1' }), row('c', { loader: 'Fabric', game: '1.21.1' })];
	const groups = [{ categoryId: 'g', rowIds: ['a'] }, { categoryId: 'none', rowIds: [] }] as never;
	const count = (set: LibraryFilterSet) => set.apply(rows, factsOf, groups, 'Vanilla').length;
	const neo = new LibraryFilterSet([{ kind: 'loader', value: 'NeoForge' }]);
	assert.deepEqual([...neo.valueCounts('game', ['26.3', '1.21.1'], count)], [['26.3', 0], ['1.21.1', 1]]);
	assert.deepEqual([...neo.valueCounts('loader', ['Fabric', 'NeoForge'], count)], [['Fabric', 2], ['NeoForge', 1]]);
	assert.deepEqual([...neo.valueCounts('category', ['g', 'none'], count)], [['g', 0], ['none', 0]]);
});

test('убрал версию, и загрузчик, который без неё пуст, снимается сам', () => {
	const rows = [row('a', { loader: 'Fabric', game: '26.3' }), row('b', { loader: 'NeoForge', game: '1.21.1' })];
	const count = (set: LibraryFilterSet) => set.apply(rows, factsOf, [], 'Vanilla').length;
	const set = new LibraryFilterSet([{ kind: 'game', value: '26.3' }, { kind: 'loader', value: 'NeoForge' }]);
	assert.deepEqual(set.fitted('game', count).items, [{ kind: 'game', value: '26.3' }]);
	assert.deepEqual(set.fitted('loader', count).items, [{ kind: 'loader', value: 'NeoForge' }]);
	const fine = new LibraryFilterSet([{ kind: 'game', value: '26.3' }]);
	assert.equal(fine.fitted('game', count), fine);
});
