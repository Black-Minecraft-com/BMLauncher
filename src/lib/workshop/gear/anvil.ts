import type { Charm } from './api.ts';

export type Book = { id: string; level: number };
export type Stack = { base: boolean; books: Book[] };
export type Step = { left: Stack; right: Stack; cost: number };
export type Plan = { steps: Step[]; levels: number };

const MOST_COST = 39;
const MOST_BOOKS = 12;

type Way = { total: number; steps: number; from: [number, number, number, number] | null };

const toll = (works: number) => 2 ** works - 1;
export const bookWeight = (charm: Pick<Charm, 'weight'>) => Math.max(1, Math.floor(charm.weight / 2));

export function anvilPlan(charms: readonly (Pick<Charm, 'id' | 'weight'> & { level: number })[], onItem: boolean, renamed: boolean): Plan | null {
	const n = charms.length;
	if (!n || n > MOST_BOOKS) return null;
	const all = (1 << n) - 1;
	const worth = Array.from({ length: all + 1 }, () => 0);
	for (let mask = 1; mask <= all; mask++) {
		const low = 31 - Math.clz32(mask & -mask);
		worth[mask] = worth[mask & (mask - 1)] + charms[low].level * bookWeight(charms[low]);
	}
	const books: Map<number, Way>[] = Array.from({ length: all + 1 }, () => new Map());
	const items: Map<number, Way>[] = Array.from({ length: all + 1 }, () => new Map());
	const put = (table: Map<number, Way>, works: number, way: Way) => {
		const old = table.get(works);
		if (!old || way.total < old.total) table.set(works, way);
	};
	const join = (out: Map<number, Way>, lefts: Map<number, Way>, right: number, extra: number, left: number) => {
		for (const [a, before] of lefts)
			for (const [b, beside] of books[right]) {
				const cost = worth[right] + toll(a) + toll(b) + extra;
				if (cost > MOST_COST) continue;
				put(out, Math.max(a, b) + 1, { total: before.total + beside.total + cost, steps: cost, from: [left, a, right, b] });
			}
	};
	items[0].set(0, { total: 0, steps: 0, from: null });
	const last = (mask: number) => (renamed && mask === all ? 1 : 0);
	for (let mask = 1; mask <= all; mask++) {
		if (!(mask & (mask - 1))) books[mask].set(0, { total: 0, steps: 0, from: null });
		for (let right = (mask - 1) & mask; right; right = (right - 1) & mask) join(books[mask], books[mask ^ right], right, onItem ? 0 : last(mask), mask ^ right);
	}
	for (let mask = 1; onItem && mask <= all; mask++)
		for (let right = mask; right; right = (right - 1) & mask) join(items[mask], items[mask ^ right], right, last(mask), mask ^ right);
	const table = onItem ? items : books;
	const best = [...table[all]].sort(([a, x], [b, y]) => x.total - y.total || a - b)[0];
	if (!best) return null;
	const stackOf = (mask: number, base: boolean): Stack => ({ base, books: charms.filter((_, i) => mask & (1 << i)).map(({ id, level }) => ({ id, level })) });
	const steps: Step[] = [];
	const walk = (mask: number, works: number, base: boolean) => {
		const way = (base ? items : books)[mask].get(works)!;
		if (!way.from) return;
		const [left, a, right, b] = way.from;
		walk(right, b, false);
		walk(left, a, base);
		steps.push({ left: stackOf(left, base), right: stackOf(right, false), cost: way.steps });
	};
	walk(all, best[0], onItem);
	return { steps, levels: best[1].total };
}
