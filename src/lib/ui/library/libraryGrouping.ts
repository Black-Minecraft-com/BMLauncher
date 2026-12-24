import { GameVersionOrder } from './libraryOrder.ts';
import type { CategoryRef, GroupMode, RowFacts, RowGroup } from './libraryTypes.ts';

export type GroupLabels = {
	vanilla: string;
	uncategorized: string;
};

export class LibraryGrouping<T extends { rowId: string }> {
	private readonly facts: (row: T) => RowFacts;
	private readonly labels: () => GroupLabels;

	constructor(facts: (row: T) => RowFacts, labels: () => GroupLabels) {
		this.facts = facts;
		this.labels = labels;
	}

	group(rows: readonly T[], mode: GroupMode, categories: readonly CategoryRef[]): RowGroup<T>[] {
		switch (mode) {
			case 'none':
				return [{ key: 'all', label: '', emoji: null, rows: [...rows] }];
			case 'category':
				return this.byCategory(rows, categories);
			case 'loader':
				return this.byKey(rows, (r) => this.facts(r).loader ?? this.labels().vanilla, (a, b) => a.localeCompare(b));
			case 'game':
				return this.byKey(rows, (r) => this.facts(r).game, (a, b) => GameVersionOrder.compare(b, a));
		}
	}

	private byKey(rows: readonly T[], keyOf: (row: T) => string, order: (a: string, b: string) => number): RowGroup<T>[] {
		const map = new Map<string, T[]>();
		for (const row of rows) {
			const key = keyOf(row);
			const list = map.get(key);
			if (list) list.push(row);
			else map.set(key, [row]);
		}
		return [...map]
			.sort(([a], [b]) => order(a, b))
			.map(([key, list]) => ({ key, label: key, emoji: null, rows: list }));
	}

	private byCategory(rows: readonly T[], categories: readonly CategoryRef[]): RowGroup<T>[] {
		const groups: RowGroup<T>[] = [];
		const placed = new Set<string>();
		for (const cat of categories) {
			const ids = new Set(cat.rowIds);
			const inside = rows.filter((r) => ids.has(r.rowId));
			inside.forEach((r) => placed.add(r.rowId));
			if (inside.length) groups.push({ key: cat.categoryId, label: cat.label, emoji: cat.emoji, rows: inside });
		}
		const rest = rows.filter((r) => !placed.has(r.rowId));
		if (rest.length) groups.push({ key: 'none', label: this.labels().uncategorized, emoji: null, rows: rest });
		return groups;
	}
}
