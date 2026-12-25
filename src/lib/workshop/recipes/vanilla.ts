import type { Raw, RecipeKit } from './api.ts';
import { blank, blankSlots, FURNACE_TIME, OVENS, SIDE, type Need, type Oven, type Recipe, type Station } from './design.ts';
import { kindOf, short, type Dialect } from './dialect.ts';

export type Known = { key: string; raw: Raw; recipe: Recipe; rich: boolean };

function names(raw: unknown): { ids: string[]; groups: string[] } {
	const found = { ids: [] as string[], groups: [] as string[] };
	for (const one of [raw].flat()) {
		const about = one as Raw | string | null;
		const tag = typeof about === 'string' ? (about.startsWith('#') ? about.slice(1) : null) : about?.tag;
		if (tag) found.groups.push(short(String(tag)));
		else if (typeof about === 'string') found.ids.push(short(about));
		else if (about?.item) found.ids.push(short(String(about.item)));
	}
	return found;
}

export function readNeed(kit: RecipeKit, raw: unknown): Need | null {
	const { ids, groups } = names(raw);
	const all = [...new Set([...ids, ...groups.flatMap((g) => kit.groups[g] ?? [])])];
	if (!all.length) return null;
	if (groups.length === 1 && !ids.length) return { id: all[0], group: groups[0] };
	return all.length > 1 ? { id: all[0], any: all } : { id: all[0] };
}

function resultOf(raw: Raw): { id: string; count: number } | null {
	const about = raw.result as Raw | string | undefined;
	if (!about) return null;
	const id = typeof about === 'string' ? about : String(about.id ?? about.item ?? '');
	if (!id) return null;
	const count = typeof about === 'object' && about.count ? about.count : raw.count;
	return { id: short(id), count: Number(count ?? 1) };
}

export function readKnown(kit: RecipeKit, dialect: Dialect, raw: Raw): Recipe | null {
	const result = resultOf(raw);
	if (!result) return null;
	const kind = kindOf(raw);
	const slots = blankSlots();
	const need = (about: unknown) => readNeed(kit, about);
	const made = (station: Station, cells: (Need | null)[], more: Partial<Recipe> = {}): Recipe | null => {
		if (!cells.some((c) => c)) return null;
		slots[station] = cells;
		return { ...blank(station), slots, result: result.id, count: result.count, ...more };
	};
	if (kind === 'crafting_shaped') {
		const rows = (raw.pattern as string[] | undefined) ?? [];
		const key = (raw.key as Raw | undefined) ?? {};
		return made('table', Array.from({ length: SIDE * SIDE }, (_, i) => need(key[rows[Math.floor(i / SIDE)]?.[i % SIDE] ?? ' '])));
	}
	if (kind === 'crafting_shapeless') {
		const list = ((raw.ingredients as unknown[] | undefined) ?? []).map(need);
		return list.length > SIDE * SIDE ? null : made('table', Array.from({ length: SIDE * SIDE }, (_, i) => list[i] ?? null), { loose: true });
	}
	if (kind === 'stonecutting') return made('cutter', [need(raw.ingredient)]);
	if (kind === 'smithing' || kind === 'smithing_transform') return made('smith', [need(raw.template), need(raw.base), need(raw.addition)]);
	const oven = OVENS.find((o) => o === kind);
	if (!oven) return null;
	const time = Math.round((Number(raw.cookingtime ?? dialect.ovens[oven]) * (dialect.ovens.smelting ?? FURNACE_TIME)) / (dialect.ovens[oven] ?? FURNACE_TIME));
	return made('furnace', [need(raw.ingredient)], { ovens: [oven], time, xp: Number(raw.experience ?? 0) });
}

export function allKnown(kit: RecipeKit, dialect: Dialect): Known[] {
	return Object.entries(kit.recipes).flatMap(([key, raw]) => {
		const recipe = readKnown(kit, dialect, raw);
		return recipe ? [{ key, raw, recipe, rich: !!(raw.result as Raw | undefined)?.components }] : [];
	});
}

export function gathered(known: readonly Known[]): Recipe[] {
	const out = new Map<string, Recipe>();
	for (const { recipe, rich } of known) {
		if (rich) continue;
		const mark = recipe.station === 'furnace' ? `${recipe.result} ${JSON.stringify(recipe.slots.furnace)}` : `${out.size}`;
		const same = out.get(mark);
		out.set(mark, same ? { ...same, ovens: OVENS.filter((o: Oven) => same.ovens.includes(o) || recipe.ovens.includes(o)) } : recipe);
	}
	return [...out.values()];
}
