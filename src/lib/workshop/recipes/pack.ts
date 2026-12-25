import type { Entry, Pages, Raw, RecipeKit } from './api.ts';
import { clashes, narrowed } from './clash.ts';
import { needsOf, slotsOf, type Recipe } from './design.ts';
import { writeRecipe, type Dialect } from './dialect.ts';
import { readKnown, type Known } from './vanilla.ts';

export const HOME = 'bm_workshop';
export const BOOK = 'bm-recipes.json';
const LAYER = 'here';

export type Trouble = 'empty' | 'result' | 'gone' | 'template';

export function trouble(kit: RecipeKit, dialect: Dialect, recipe: Recipe): Trouble | null {
	if (!needsOf(recipe).length) return 'empty';
	const known = new Set(kit.things.map((t) => t.id));
	const there = (dialect.cutter || recipe.station !== 'cutter') && (dialect.smith !== 'none' || recipe.station !== 'smith');
	if (!there || needsOf(recipe).some((n) => !known.has(n.id) || (n.group && !kit.groups[n.group]))) return 'gone';
	if (recipe.station === 'smith' && slotsOf(recipe).some((n, i) => !n && (i > 0 || dialect.smith === 'template'))) return 'template';
	if (!recipe.result) return 'result';
	return known.has(recipe.result) ? null : 'gone';
}

export type Fate = { known: Known; raw: Raw | null; why: 'clash' | 'alone'; by: Recipe };

export function fates(kit: RecipeKit, dialect: Dialect, known: readonly Known[], recipes: readonly Recipe[]): Fate[] {
	const out: Fate[] = [];
	for (const one of known) {
		let { raw, recipe } = one;
		let fate: Fate | null = null;
		for (const mine of recipes) {
			if (mine.alone && mine.result === recipe.result) {
				fate = { known: one, raw: null, why: 'alone', by: mine };
				break;
			}
			if (!clashes(kit, mine, recipe)) continue;
			const rest = narrowed(kit, dialect, raw, mine);
			const read = rest && readKnown(kit, dialect, rest);
			fate = { known: one, raw: read ? rest : null, why: 'clash', by: mine };
			if (!read) break;
			raw = rest!;
			recipe = read;
		}
		if (fate) out.push(fate);
	}
	return out;
}

export const slugOf = ({ id, recipe }: Entry): string => `${(recipe.result ?? 'recipe').replace(/[^a-z0-9_]/g, '_')}_${id.replace(/[^a-z0-9]/gi, '').toLowerCase().slice(0, 8)}`;

const NOBODY_HAS = 'barrier';

function stand(dialect: Dialect, one: Known, by: Recipe, group: string): Raw {
	const usable = by.station !== 'cutter';
	const mine = writeRecipe(dialect, usable ? by : { ...one.recipe, station: 'cutter', slots: { ...by.slots, cutter: [{ id: NOBODY_HAS }] } })[0].raw;
	return grouped(by, mine, group);
}

const grouped = (recipe: Recipe, raw: Raw, group: string): Raw => (recipe.station === 'table' || recipe.station === 'furnace' ? { ...raw, group } : raw);

export function pagesOf(kit: RecipeKit, dialect: Dialect, known: readonly Known[], entries: readonly Entry[], about: string): Pages {
	if (!entries.length) return {};
	const { recipe: dir, advancement } = kit.folders;
	const root = dialect.layered ? `${LAYER}/data` : 'data';
	const pages: Record<string, unknown> = {};
	const slugs = new Map<Recipe, string>();
	for (const entry of entries) {
		if (trouble(kit, dialect, entry.recipe)) continue;
		const slug = slugOf(entry);
		slugs.set(entry.recipe, slug);
		const sheets = writeRecipe(dialect, entry.recipe);
		for (const { tail, raw } of sheets) pages[`${root}/${HOME}/${dir}/${slug}${tail}.json`] = grouped(entry.recipe, raw, slug);
		pages[`${root}/${HOME}/${advancement}/${slug}.json`] = {
			criteria: { here: { trigger: 'minecraft:tick' } },
			rewards: { recipes: sheets.map(({ tail }) => `${HOME}:${slug}${tail}`) }
		};
	}
	for (const { known: one, raw, by } of fates(kit, dialect, known, [...slugs.keys()])) {
		pages[`${root}/minecraft/${dir}/${one.key}.json`] = raw ?? stand(dialect, one, by, slugs.get(by)!);
	}
	const [major, minor] = kit.pack;
	const formats = dialect.layered ? { min_format: [major, minor], max_format: major } : { pack_format: major };
	pages['pack.mcmeta'] = { pack: { description: about, ...formats }, ...(dialect.layered ? { overlays: { entries: [{ directory: LAYER, ...formats }] } } : {}) };
	pages[BOOK] = { version: kit.version, entries };
	return Object.fromEntries(Object.entries(pages).map(([path, page]) => [path, JSON.stringify(page, null, '\t')]));
}
