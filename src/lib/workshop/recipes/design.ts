export const STATIONS = ['table', 'furnace', 'cutter', 'smith'] as const;
export const OVENS = ['smelting', 'blasting', 'smoking', 'campfire_cooking'] as const;
export type Station = (typeof STATIONS)[number];
export type Oven = (typeof OVENS)[number];

export type Need = { id: string; group?: string; any?: readonly string[] };
export type Slots = readonly (Need | null)[];
export type Recipe = {
	station: Station;
	slots: Readonly<Record<Station, Slots>>;
	loose: boolean;
	ovens: readonly Oven[];
	time: number;
	xp: number;
	result: string | null;
	count: number;
	alone: boolean;
};

export const SIZES: Record<Station, number> = { table: 9, furnace: 1, cutter: 1, smith: 3 };
export const SIDE = 3;
export const TICKS = 20;
export const FURNACE_TIME = 200;
export const MOST_TIME = 6000;
export const MOST_XP = 100;
const MOST_COUNT = 99;

const NAME = /^[a-z0-9_./-]+$/;
const named = (x: unknown): x is string => typeof x === 'string' && NAME.test(x);
const between = (x: unknown, low: number, high: number, other: number) => (typeof x === 'number' && Number.isFinite(x) ? Math.max(low, Math.min(high, x)) : other);

export const blankSlots = (): Record<Station, Slots> => ({ table: Array(9).fill(null), furnace: [null], cutter: [null], smith: [null, null, null] });

export function blank(station: Station = 'table'): Recipe {
	return { station, slots: blankSlots(), loose: false, ovens: ['smelting'], time: FURNACE_TIME, xp: 0.1, result: null, count: 1, alone: false };
}

function readNeed(raw: unknown): Need | null {
	const need = raw as Record<string, unknown> | null;
	if (!need || !named(need.id)) return null;
	const any = Array.isArray(need.any) ? need.any.filter(named) : [];
	return { id: need.id, ...(named(need.group) ? { group: need.group } : any.length > 1 ? { any } : {}) };
}

export function readRecipe(raw: unknown): Recipe | null {
	const from = raw as Record<string, unknown> | null;
	const station = STATIONS.find((s) => s === from?.station);
	if (!from || !station) return null;
	const slots = from.slots as Record<string, unknown> | undefined;
	const cells = (at: Station): Slots => Array.from({ length: SIZES[at] }, (_, i) => readNeed((slots?.[at] as unknown[] | undefined)?.[i]));
	const ovens = OVENS.filter((o) => Array.isArray(from.ovens) && from.ovens.includes(o));
	return {
		station,
		slots: { table: cells('table'), furnace: cells('furnace'), cutter: cells('cutter'), smith: cells('smith') },
		loose: from.loose === true,
		ovens: ovens.length ? ovens : ['smelting'],
		time: Math.round(between(from.time, 1, MOST_TIME, FURNACE_TIME)),
		xp: between(from.xp, 0, MOST_XP, 0),
		result: named(from.result) ? from.result : null,
		count: Math.round(between(from.count, 1, MOST_COUNT, 1)),
		alone: from.alone === true
	};
}

export const slotsOf = (recipe: Recipe): Slots => recipe.slots[recipe.station];
export const needsOf = (recipe: Recipe): Need[] => slotsOf(recipe).filter((n) => !!n);
export const sameNeed = (a: Need | null, b: Need | null): boolean => a === b || (!!a && !!b && a.id === b.id && a.group === b.group && a.any?.join() === b.any?.join());
export const sameRecipe = (a: Recipe, b: Recipe): boolean => a === b || JSON.stringify(readRecipe(a)) === JSON.stringify(readRecipe(b));

export type Grid<T> = { wide: number; high: number; cells: (T | null)[] };

export function trimmed<T>(cells: readonly (T | null)[], side = SIDE): Grid<T> {
	const at = cells.flatMap((c, i) => (c ? [[i % side, Math.floor(i / side)]] : []));
	if (!at.length) return { wide: 0, high: 0, cells: [] };
	const [xs, ys] = [at.map(([x]) => x), at.map(([, y]) => y)];
	const [left, top] = [Math.min(...xs), Math.min(...ys)];
	const [wide, high] = [Math.max(...xs) - left + 1, Math.max(...ys) - top + 1];
	return { wide, high, cells: Array.from({ length: wide * high }, (_, i) => cells[(top + Math.floor(i / wide)) * side + left + (i % wide)]) };
}

export function fitsPocket(recipe: Recipe): boolean {
	if (recipe.station !== 'table') return false;
	if (recipe.loose) return needsOf(recipe).length <= 4;
	const { wide, high } = trimmed(slotsOf(recipe));
	return wide <= 2 && high <= 2;
}
