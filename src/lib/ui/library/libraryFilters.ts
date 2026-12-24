import type { CategoryRef, RowFacts } from './libraryTypes.ts';

export type LibraryFilter =
	| { kind: 'favorites' }
	| { kind: 'loader'; value: string }
	| { kind: 'game'; value: string }
	| { kind: 'category'; value: string };

export class LibraryFilterSet {
	readonly items: readonly LibraryFilter[];

	constructor(items: readonly LibraryFilter[] = []) {
		this.items = items;
	}

	static same(a: LibraryFilter, b: LibraryFilter): boolean {
		if (a.kind !== b.kind) return false;
		if (a.kind === 'favorites') return true;
		return a.value === (b as { value: string }).value;
	}

	has(filter: LibraryFilter): boolean {
		return this.items.some((x) => LibraryFilterSet.same(x, filter));
	}

	with(filter: LibraryFilter): LibraryFilterSet {
		return this.has(filter) ? this : new LibraryFilterSet([...this.items, filter]);
	}

	without(filter: LibraryFilter): LibraryFilterSet {
		return new LibraryFilterSet(this.items.filter((x) => !LibraryFilterSet.same(x, filter)));
	}

	toggled(filter: LibraryFilter): LibraryFilterSet {
		return this.has(filter) ? this.without(filter) : this.with(filter);
	}

	valueCounts(kind: LibraryFilter['kind'], values: readonly string[], count: (set: LibraryFilterSet) => number): Map<string, number> {
		const others = this.items.filter((x) => x.kind !== kind);
		const narrowed = (value: string) => new LibraryFilterSet([...others, { kind, value } as LibraryFilter]);
		return new Map(values.map((value) => [value, count(narrowed(value))]));
	}

	fitted(kind: LibraryFilter['kind'], count: (set: LibraryFilterSet) => number): LibraryFilterSet {
		if (count(this) > 0) return this;
		const kept = new Set(this.items.filter((x) => x.kind === kind));
		for (const other of new Set(this.items.map((x) => x.kind))) {
			if (other === kind) continue;
			const base = [...kept];
			for (const item of this.items) {
				if (item.kind === other && count(new LibraryFilterSet([...base, item])) > 0) kept.add(item);
			}
		}
		return new LibraryFilterSet(this.items.filter((x) => kept.has(x)));
	}

	get empty(): boolean {
		return this.items.length === 0;
	}

	apply<T extends { rowId: string; isFavorite: boolean }>(
		rows: readonly T[],
		facts: (row: T) => RowFacts,
		categories: readonly CategoryRef[],
		vanilla: string
	): T[] {
		const byKind = (kind: LibraryFilter['kind']) => this.items.filter((x) => x.kind === kind);
		const loaders = byKind('loader').map((x) => (x as { value: string }).value);
		const games = byKind('game').map((x) => (x as { value: string }).value);
		const cats = byKind('category').map((x) => (x as { value: string }).value);
		const favorites = byKind('favorites').length > 0;
		const catIds = cats.map((id) => new Set(categories.find((c) => c.categoryId === id)?.rowIds ?? []));
		return rows.filter((row) => {
			const f = facts(row);
			if (favorites && !row.isFavorite) return false;
			if (loaders.length && !loaders.includes(f.loader ?? vanilla)) return false;
			if (games.length && !games.includes(f.game)) return false;
			if (catIds.length && !catIds.some((ids) => ids.has(row.rowId))) return false;
			return true;
		});
	}
}
