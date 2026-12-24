import type { RowFacts, SortDir, SortKey, SortableRow } from './libraryTypes.ts';

export class GameVersionOrder {
	static compare(a: string, b: string): number {
		const pa = a.split('.').map(Number);
		const pb = b.split('.').map(Number);
		if (pa.some(Number.isNaN) || pb.some(Number.isNaN)) return a.localeCompare(b, undefined, { numeric: true });
		for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
			const d = (pa[i] ?? 0) - (pb[i] ?? 0);
			if (d) return d;
		}
		return 0;
	}
}

export class LibraryOrder<T extends SortableRow> {
	private readonly facts: (row: T) => RowFacts;

	constructor(facts: (row: T) => RowFacts) {
		this.facts = facts;
	}

	sort(rows: readonly T[], key: SortKey, dir: SortDir): T[] {
		const sign = dir === 'asc' ? 1 : -1;
		return [...rows].sort((a, b) => this.compareBy(a, b, key, sign) || this.byName(a, b));
	}

	private compareBy(a: T, b: T, key: SortKey, sign: number): number {
		switch (key) {
			case 'name':
				return sign * this.byName(a, b);
			case 'loader':
				return this.textOrNull(this.facts(a).loader, this.facts(b).loader, sign);
			case 'game':
				return sign * GameVersionOrder.compare(this.facts(a).game, this.facts(b).game);
			case 'hours':
				return sign * (a.totalSeconds - b.totalSeconds);
			case 'lastPlayed':
				return this.numberOrNull(a.lastPlayed, b.lastPlayed, sign);
			case 'created':
				return this.numberOrNull(a.createdAt, b.createdAt, sign);
			case 'modified':
				return this.numberOrNull(a.modifiedAt, b.modifiedAt, sign);
		}
	}

	private byName(a: T, b: T): number {
		return this.facts(a).name.localeCompare(this.facts(b).name, undefined, { numeric: true, sensitivity: 'base' });
	}

	private numberOrNull(a: number | null, b: number | null, sign: number): number {
		if (a === null && b === null) return 0;
		if (a === null) return 1;
		if (b === null) return -1;
		return sign * (a - b);
	}

	private textOrNull(a: string | null, b: string | null, sign: number): number {
		const left = a ?? '';
		const right = b ?? '';
		if (!left && !right) return 0;
		if (!left) return 1;
		if (!right) return -1;
		return sign * left.localeCompare(right, undefined, { sensitivity: 'base' });
	}
}
