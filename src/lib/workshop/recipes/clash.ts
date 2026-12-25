import type { Raw, RecipeKit } from './api.ts';
import { slotsOf, trimmed, type Need, type Recipe } from './design.ts';
import { kindOf, writeNeed, type Dialect } from './dialect.ts';
import { readNeed } from './vanilla.ts';

type Pile = ReadonlySet<string>;

export const idsOf = (kit: RecipeKit, need: Need): readonly string[] => (need.group ? (kit.groups[need.group] ?? [need.id]) : (need.any ?? [need.id]));

const piles = (kit: RecipeKit, recipe: Recipe): (Pile | null)[] => slotsOf(recipe).map((need) => need && new Set(idsOf(kit, need)));
const meet = (a: Pile, b: Pile): boolean => [...a].some((id) => b.has(id));

function paired(left: Pile[], right: Pile[], used: Set<number> = new Set()): boolean {
	const [first, ...rest] = left;
	if (!first) return true;
	return right.some((pile, i) => {
		if (used.has(i) || !meet(first, pile)) return false;
		return paired(rest, right, new Set([...used, i]));
	});
}

function laidAlike(a: (Pile | null)[], b: (Pile | null)[]): boolean {
	const [one, two] = [trimmed(a), trimmed(b)];
	if (one.wide !== two.wide || one.high !== two.high) return false;
	const alike = (at: (i: number) => number) => one.cells.every((pile, i) => (pile && two.cells[at(i)] ? meet(pile, two.cells[at(i)]!) : pile === two.cells[at(i)]));
	const { wide } = one;
	return alike((i) => i) || alike((i) => i - (i % wide) + wide - 1 - (i % wide));
}

export function clashes(kit: RecipeKit, mine: Recipe, other: Recipe): boolean {
	if (mine.station !== other.station || mine.station === 'cutter') return false;
	if (mine.station === 'furnace' && !mine.ovens.some((o) => other.ovens.includes(o))) return false;
	const [a, b] = [piles(kit, mine), piles(kit, other)];
	const [left, right] = [a.filter((p) => !!p), b.filter((p) => !!p)];
	if (left.length !== right.length || !left.length) return false;
	if (mine.station !== 'table') return a.every((pile, i) => (pile && b[i] ? meet(pile, b[i]) : pile === b[i]));
	return mine.loose || other.loose ? paired(left, right) : laidAlike(a, b);
}

export function narrowed(kit: RecipeKit, dialect: Dialect, raw: Raw, mine: Recipe): Raw | null {
	const taken = new Set(slotsOf(mine).flatMap((need) => (need ? idsOf(kit, need) : [])));
	const left = (about: unknown): string[] => {
		const need = readNeed(kit, about);
		return need ? idsOf(kit, need).filter((id) => !taken.has(id)) : [];
	};
	const write = (ids: string[]) => writeNeed(dialect, { id: ids[0], any: ids });
	const best = (list: [string, unknown][]) => list.map(([at, about]) => ({ at, ids: left(about) })).sort((a, b) => b.ids.length - a.ids.length)[0];
	const place = kindOf(raw) === 'crafting_shaped' ? 'key' : Array.isArray(raw.ingredients) ? 'ingredients' : null;
	if (!place) {
		const pick = best(['ingredient', 'template', 'base', 'addition'].filter((k) => raw[k] !== undefined).map((k) => [k, raw[k]]));
		return pick?.ids.length ? { ...raw, [pick.at]: write(pick.ids) } : null;
	}
	const pick = best(Object.entries(raw[place] as Raw));
	if (!pick?.ids.length) return null;
	if (place === 'ingredients') return { ...raw, ingredients: (raw.ingredients as unknown[]).map((x, i) => (String(i) === pick.at ? write(pick.ids) : x)) };
	return { ...raw, key: { ...(raw.key as Raw), [pick.at]: write(pick.ids) } };
}
