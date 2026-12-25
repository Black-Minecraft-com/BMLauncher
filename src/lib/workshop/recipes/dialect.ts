import type { Raw, RecipeKit } from './api.ts';
import { FURNACE_TIME, OVENS, slotsOf, TICKS, trimmed, type Need, type Oven, type Recipe } from './design.ts';

export type Dialect = {
	plainNeeds: boolean;
	resultKey: 'id' | 'item';
	cookedPlain: boolean;
	countBeside: boolean;
	smith: 'none' | 'pair' | 'template';
	cutter: boolean;
	ovens: Partial<Record<Oven, number>>;
	layered: boolean;
	groups: string[];
};

const LAYERED_SINCE = 82;
const MOD = 'minecraft:';

export const short = (name: string): string => (name.startsWith(MOD) ? name.slice(MOD.length) : name);
const long = (name: string): string => MOD + name;
export const kindOf = (raw: Raw): string => short(String(raw.type ?? ''));

export function rawNeeds(raw: Raw): unknown[] {
	const list = Array.isArray(raw.ingredients) ? raw.ingredients : raw.key ? Object.values(raw.key as Raw) : [raw.ingredient, raw.template, raw.base, raw.addition];
	return list.filter((x) => x !== undefined);
}

const namesOf = (need: unknown): string[] => (Array.isArray(need) ? need.flatMap(namesOf) : typeof need === 'string' ? [need] : need && typeof need === 'object' ? [(need as Raw).tag ? `#${(need as Raw).tag}` : String((need as Raw).item ?? '')] : []);

export function readDialect(kit: RecipeKit): Dialect {
	const all = Object.values(kit.recipes);
	const of = (kind: string) => all.filter((r) => kindOf(r) === kind);
	const result = (r: Raw | undefined) => r?.result as Raw | string | undefined;
	const [shaped] = of('crafting_shaped');
	const [cooked] = of('smelting');
	const [cut] = of('stonecutting');
	const usual = (oven: Oven): number | undefined => {
		const tally = new Map<number, number>();
		for (const r of of(oven)) tally.set(Number(r.cookingtime), (tally.get(Number(r.cookingtime)) ?? 0) + 1);
		return [...tally].sort((a, b) => b[1] - a[1])[0]?.[0];
	};
	const tags = all.flatMap(rawNeeds).flatMap(namesOf).filter((n) => n.startsWith('#')).map((n) => short(n.slice(1)));
	return {
		plainNeeds: all.some((r) => [rawNeeds(r)[0]].flat().some((n) => typeof n === 'string')),
		resultKey: typeof result(shaped) === 'object' && 'item' in (result(shaped) as Raw) ? 'item' : 'id',
		cookedPlain: typeof result(cooked) === 'string',
		countBeside: !!cut && 'count' in cut,
		smith: of('smithing_transform').some((r) => 'template' in r) ? 'template' : of('smithing').length ? 'pair' : 'none',
		cutter: !!cut,
		ovens: Object.fromEntries(OVENS.flatMap((o) => (usual(o) ? [[o, usual(o)!]] : []))),
		layered: kit.pack[0] >= LAYERED_SINCE,
		groups: [...new Set(tags)].filter((name) => kit.groups[name]?.length > 1)
	};
}

export function writeNeed(dialect: Dialect, need: Need): unknown {
	const { plainNeeds } = dialect;
	if (need.group) return plainNeeds ? `#${long(need.group)}` : { tag: long(need.group) };
	const one = (id: string) => (plainNeeds ? long(id) : { item: long(id) });
	return need.any && need.any.length > 1 ? need.any.map(one) : one(need.any?.[0] ?? need.id);
}

const LETTERS = 'ABCDEFGHI';

function shaped(dialect: Dialect, recipe: Recipe): Raw {
	const { wide, cells } = trimmed(slotsOf(recipe));
	const key = new Map<string, unknown>();
	const text = cells.map((need) => {
		if (!need) return ' ';
		const made = JSON.stringify(writeNeed(dialect, need));
		if (!key.has(made)) key.set(made, LETTERS[key.size]);
		return key.get(made);
	});
	const pattern = Array.from({ length: cells.length / wide }, (_, y) => text.slice(y * wide, (y + 1) * wide).join(''));
	return { type: 'minecraft:crafting_shaped', pattern, key: Object.fromEntries([...key].map(([made, letter]) => [letter, JSON.parse(made)])) };
}

export function ovenTime(dialect: Dialect, oven: Oven, time: number): number {
	return Math.max(1, Math.round((time * (dialect.ovens[oven] ?? FURNACE_TIME)) / (dialect.ovens.smelting ?? FURNACE_TIME)));
}

export function ovenSeconds(dialect: Dialect, oven: Oven, time: number): number {
	const quick = (oven === 'blasting' || oven === 'smoking') && dialect.ovens[oven] === dialect.ovens.smelting;
	return ovenTime(dialect, oven, time) / TICKS / (quick ? 2 : 1);
}

export type Sheet = { tail: string; raw: Raw };

export function writeRecipe(dialect: Dialect, recipe: Recipe): Sheet[] {
	const slots = slotsOf(recipe);
	const id = long(recipe.result ?? 'air');
	const stack = { [dialect.resultKey]: id, count: recipe.count };
	const need = (at: number) => writeNeed(dialect, slots[at]!);
	if (recipe.station === 'table') {
		const raw = recipe.loose ? { type: 'minecraft:crafting_shapeless', ingredients: slots.filter((n) => !!n).map((n) => writeNeed(dialect, n)) } : shaped(dialect, recipe);
		return [{ tail: '', raw: { ...raw, result: stack } }];
	}
	if (recipe.station === 'cutter') {
		const result = dialect.countBeside ? { result: id, count: recipe.count } : { result: stack };
		return [{ tail: '', raw: { type: 'minecraft:stonecutting', ingredient: need(0), ...result } }];
	}
	if (recipe.station === 'smith') {
		const result = { [dialect.resultKey]: id };
		if (dialect.smith === 'template') return [{ tail: '', raw: { type: 'minecraft:smithing_transform', template: need(0), base: need(1), addition: need(2), result } }];
		const [base, addition] = [slots[1]!, slots[2]!].map(({ id, group }) => writeNeed(dialect, { id, group }));
		return [{ tail: '', raw: { type: 'minecraft:smithing', base, addition, result } }];
	}
	return recipe.ovens
		.filter((oven) => dialect.ovens[oven])
		.map((oven) => ({
			tail: oven === 'smelting' ? '' : `_${oven}`,
			raw: { type: `minecraft:${oven}`, ingredient: need(0), result: dialect.cookedPlain ? id : { [dialect.resultKey]: id }, experience: recipe.xp, cookingtime: ovenTime(dialect, oven, recipe.time) }
		}));
}
