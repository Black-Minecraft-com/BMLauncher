import { SvelteMap } from 'svelte/reactivity';
import { i18n, t } from '#lib/i18n/index.svelte.ts';
import { History } from '#lib/skins/draw/history.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { openVersion } from '../opening.ts';
import { recipesApi, type Entry, type RecipeKit, type Thing } from './api.ts';
import { idsOf } from './clash.ts';
import { blank, MOST_TIME, needsOf, OVENS, readRecipe, sameNeed, sameRecipe, slotsOf, type Need, type Oven, type Recipe, type Station } from './design.ts';
import { readDialect } from './dialect.ts';
import { Icons } from './icons.ts';
import { fates, trouble } from './pack.ts';
import { PRESETS } from './presets.ts';
import { BLOCKS, OVEN_BLOCKS } from './scene.ts';
import { Solids } from './solid.ts';
import { mostOf } from './stacks.ts';
import { allKnown, gathered } from './vanilla.ts';

const DRAFT = 'recipe-draft';
const VERSION = 'banner-version';
const MOST_GROUPS = 3;
const DULL = /command_block|barrier|structure_|jigsaw|debug_stick|light$|knowledge_book|spawn_egg|bedrock|end_portal|infested|test_/;

type Work = { recipe: Recipe; savedId: string | null };
export type Spot = number | 'result';
export type Choice = { need: Need; ids: readonly string[] };

function readDraft(): Work {
	try {
		const raw = JSON.parse(localStorage.getItem(DRAFT) ?? 'null');
		const recipe = readRecipe(raw?.recipe);
		if (recipe) return { recipe, savedId: typeof raw.savedId === 'string' ? raw.savedId : null };
	} catch {
		void 0;
	}
	return { recipe: PRESETS[0], savedId: null };
}

export function readEntries(raw: unknown): Entry[] {
	const list = Array.isArray(raw) ? raw : (raw as { entries?: unknown } | null)?.entries;
	if (!Array.isArray(list)) return [];
	return list.flatMap((x) => {
		const recipe = readRecipe(x?.recipe);
		return recipe && typeof x.id === 'string' ? [{ id: x.id, recipe }] : [];
	});
}

export class RecipeStudio {
	#start = readDraft();
	#history = new History<Work>();
	#steps = $state(0);
	#ask = 0;
	#tuning = false;
	#icons: Icons | null = null;
	#drawn = new SvelteMap<string, string>();

	recipe = $state.raw<Recipe>(this.#start.recipe);
	savedId = $state<string | null>(this.#start.savedId);
	hand = $state.raw<Need | null>(null);
	last = $state<number | null>(null);
	beat = $state(0);
	versions = $state.raw<string[]>([]);
	version = $state<string | null>(null);
	kit = $state.raw<RecipeKit | null>(null);
	solids = $state.raw<Solids | null>(null);
	shelf = $state.raw<Entry[]>([]);
	shelfReady = $state(false);
	loading = $state(true);
	error = $state<string | null>(null);

	readonly things = $derived<ReadonlyMap<string, Thing>>(new Map(this.kit?.things.map((x) => [x.id, x])));
	readonly dialect = $derived(this.kit && readDialect(this.kit));
	readonly known = $derived(this.kit && this.dialect ? allKnown(this.kit, this.dialect) : []);
	readonly book = $derived(gathered(this.known));
	readonly stations = $derived<Station[]>(['table', 'furnace', ...(this.dialect?.cutter ? (['cutter'] as const) : []), ...(this.dialect && this.dialect.smith !== 'none' ? (['smith'] as const) : [])]);
	readonly ovens = $derived(OVENS.filter((o) => this.dialect?.ovens[o]));
	readonly slots = $derived(slotsOf(this.recipe));
	readonly spare = $derived(this.recipe.station === 'smith' && this.dialect?.smith === 'pair' ? 0 : null);
	readonly counted = $derived(this.recipe.station === 'table' || this.recipe.station === 'cutter');
	readonly most = $derived(this.recipe.result ? mostOf(this.recipe.result, this.kit?.pack[0] ?? 0) : 1);
	readonly trouble = $derived(this.kit && this.dialect ? trouble(this.kit, this.dialect, this.recipe) : null);
	readonly usual = $derived(this.recipe.result ? this.book.filter((r) => r.result === this.recipe.result) : []);
	readonly fates = $derived(this.kit && this.dialect && !this.trouble ? fates(this.kit, this.dialect, this.known, [{ ...this.recipe, alone: false }]) : []);
	readonly block = $derived(this.recipe.station === 'furnace' ? OVEN_BLOCKS[this.recipe.ovens.find((o) => this.ovens.includes(o)) ?? 'smelting'] : BLOCKS[this.recipe.station]);
	readonly shown = $derived(this.slots.map((need, i) => (need && i !== this.spare ? this.face(need) : null)));
	readonly result = $derived(this.recipe.result && this.things.has(this.recipe.result) ? this.recipe.result : null);
	readonly canUndo = $derived(this.#steps >= 0 && this.#history.canUndo);
	readonly canRedo = $derived(this.#steps >= 0 && this.#history.canRedo);
	readonly saved = $derived(this.shelf.find((e) => e.id === this.savedId) ?? null);
	readonly fresh = $derived(!!this.saved && sameRecipe(this.saved.recipe, this.recipe));
	readonly presets = $derived(this.kit && this.dialect ? PRESETS.filter((r) => !trouble(this.kit!, this.dialect!, r)) : []);
	readonly choices = $derived.by((): Choice[] => {
		const need = this.last === null ? null : this.slots[this.last];
		if (!need || !this.kit || !this.dialect) return [];
		const seen = new Set<string>();
		const groups = this.dialect.groups
			.map((group) => ({ need: { id: need.id, group }, ids: this.kit!.groups[group].filter((id) => this.things.has(id)) }))
			.filter(({ ids }) => ids.length > 1 && ids.includes(need.id) && !seen.has(ids.join()) && seen.add(ids.join()))
			.sort((a, b) => a.ids.length - b.ids.length)
			.slice(0, MOST_GROUPS);
		const own = need.any ? [{ need, ids: need.any }] : [];
		return groups.length || own.length ? [{ need: { id: need.id }, ids: [need.id] }, ...own, ...groups] : [];
	});

	face(need: Need): string | null {
		const ids = this.kit ? idsOf(this.kit, need).filter((id) => this.things.has(id)) : [];
		if (need.group || need.any) return ids[this.beat % Math.max(1, ids.length)] ?? null;
		return ids[0] ?? null;
	}

	name(id: string): string {
		return this.things.get(id)?.name ?? id.replace(/_/g, ' ');
	}

	icon(id: string): string | null {
		return this.#drawn.get(id) ?? null;
	}

	draw(id: string) {
		if (this.#drawn.has(id) || !this.#icons) return;
		const from = this.#icons;
		void from.of(id).then((src) => {
			if (from === this.#icons && !this.#drawn.has(id)) this.#drawn.set(id, src);
		});
	}

	async open() {
		this.loading = true;
		this.error = null;
		try {
			this.versions = await openVersion({
				last: localStorage.getItem(VERSION),
				versions: recipesApi.versions,
				current: () => this.kit && this.version,
				use: (version, early) => this.use(version, early)
			});
			if (!this.versions.length) this.version = this.kit = null;
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.loading = false;
		}
		await this.#openShelf();
	}

	async #openShelf() {
		if (this.shelfReady) return;
		try {
			this.shelf = readEntries(await recipesApi.shelf());
			this.shelfReady = true;
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async use(version: string, early = false) {
		const ask = ++this.#ask;
		this.error = null;
		try {
			const kit = await recipesApi.kit(version, i18n.locale);
			if (ask !== this.#ask) return;
			this.close();
			this.version = version;
			if (!this.versions.length) this.versions = [version];
			this.kit = kit;
			this.solids = new Solids(kit);
			this.#icons = new Icons(this.solids, new Map(kit.things.map((x) => [x.id, x])));
			this.hand = null;
			this.last = null;
			localStorage.setItem(VERSION, version);
		} catch (e) {
			if (ask === this.#ask && !early) this.error = errorText(e);
		}
	}

	close() {
		this.#icons?.dispose();
		this.solids?.dispose();
		this.#icons = null;
		this.solids = null;
		this.#drawn.clear();
	}

	get #work(): Work {
		return { recipe: this.recipe, savedId: this.savedId };
	}

	#set(recipe: Recipe) {
		this.recipe = recipe;
		this.#steps += 1;
		this.#keepDraft();
	}

	#keepDraft() {
		try {
			localStorage.setItem(DRAFT, JSON.stringify(this.#work));
		} catch {
			void 0;
		}
	}

	#change(patch: Partial<Recipe>) {
		const recipe = { ...this.recipe, ...patch };
		if (sameRecipe(recipe, this.recipe)) return;
		this.#tuning = false;
		this.#history.push(this.#work);
		this.#set({ ...recipe, count: Math.max(1, Math.min(recipe.count, recipe.result ? mostOf(recipe.result, this.kit?.pack[0] ?? 0) : 1)) });
	}

	#replace({ recipe, savedId }: Work) {
		this.#history.push(this.#work);
		this.#tuning = false;
		this.last = null;
		this.savedId = savedId;
		this.#set(recipe);
	}

	undo() {
		const before = this.#history.undo(this.#work);
		if (before) this.#jump(before);
	}

	redo() {
		const after = this.#history.redo(this.#work);
		if (after) this.#jump(after);
	}

	#jump({ recipe, savedId }: Work) {
		this.last = null;
		this.savedId = savedId;
		this.#tuning = false;
		this.#set(recipe);
	}

	tune(patch: Pick<Partial<Recipe>, 'time' | 'xp'>, done: boolean) {
		if (!this.#tuning && !done) this.#history.push(this.#work);
		this.#tuning = !done;
		const time = Math.min(MOST_TIME, patch.time ?? this.recipe.time);
		this.#set({ ...this.recipe, ...patch, time });
	}

	go(station: Station) {
		this.last = null;
		this.#change({ station });
	}

	loosen(loose: boolean) {
		this.#change({ loose });
	}

	only(alone: boolean) {
		this.#change({ alone });
	}

	heat(oven: Oven) {
		const { ovens } = this.recipe;
		const next = ovens.includes(oven) ? ovens.filter((o) => o !== oven) : OVENS.filter((o) => ovens.includes(o) || o === oven);
		if (next.length) this.#change({ ovens: next });
	}

	amount(count: number) {
		if (Number.isFinite(count)) this.#change({ count: Math.max(1, Math.min(this.most, Math.round(count))) });
	}

	take(id: string) {
		this.hand = this.hand?.id === id && !this.hand.group ? null : { id };
	}

	#slot(at: number, need: Need | null) {
		const { station, slots } = this.recipe;
		this.last = need ? at : null;
		this.#change({ slots: { ...slots, [station]: slots[station].map((old, i) => (i === at ? need : old)) } });
	}

	put(spot: Spot, need: Need | null = this.hand) {
		if (spot === 'result') {
			if (need) this.#change({ result: need.id });
			return;
		}
		if (spot !== this.spare) this.#slot(spot, need);
	}

	poke(spot: Spot) {
		const { hand } = this;
		if (spot === 'result') {
			if (hand) this.put(spot, this.recipe.result === hand.id ? null : hand);
			return;
		}
		const now = this.slots[spot];
		if (hand && !sameNeed(now, hand)) return this.put(spot, hand);
		if (hand) return this.wipe(spot);
		this.last = now ? spot : null;
	}

	wipe(spot: Spot) {
		if (spot === 'result') this.#change({ result: null });
		else this.#slot(spot, null);
	}

	broaden(need: Need) {
		const { station, slots } = this.recipe;
		const old = this.last === null ? null : slots[station][this.last];
		if (!old) return;
		this.#change({ slots: { ...slots, [station]: slots[station].map((s) => (sameNeed(s, old) ? need : s)) } });
		if (this.hand && sameNeed(this.hand, old)) this.hand = need;
	}

	wear(recipe: Recipe) {
		if (!sameRecipe(recipe, this.recipe)) this.#replace({ recipe, savedId: null });
	}

	shuffle() {
		const any = <T>(list: readonly T[]): T | undefined => list[Math.floor(Math.random() * list.length)];
		const from = any(this.book.filter((r) => r.station === 'table' && needsOf(r).length > 1));
		const prize = any([...this.things.keys()].filter((id) => !DULL.test(id)));
		if (from && prize) this.wear({ ...from, result: prize, count: Math.min(from.count, mostOf(prize, this.kit?.pack[0] ?? 0)) });
	}

	begin() {
		this.#replace({ recipe: blank(this.recipe.station), savedId: null });
	}

	resume({ id, recipe }: Entry) {
		this.#replace({ recipe, savedId: id });
	}

	async #keep(shelf: Entry[]): Promise<boolean> {
		if (!this.shelfReady) await this.#openShelf();
		if (!this.shelfReady) return false;
		this.error = null;
		try {
			await recipesApi.keepShelf(shelf);
			this.shelf = shelf;
			return true;
		} catch (e) {
			this.error = errorText(e);
			return false;
		}
	}

	async save(): Promise<Entry | null> {
		if (!this.shelfReady) await this.#openShelf();
		const own = this.saved;
		const next = { id: own?.id ?? crypto.randomUUID(), recipe: this.recipe };
		if (own && this.fresh) return own;
		if (!(await this.#keep(own ? this.shelf.map((e) => (e.id === own.id ? next : e)) : [next, ...this.shelf]))) return null;
		this.savedId = next.id;
		this.#keepDraft();
		return next;
	}

	async forget(id: string) {
		if (!(await this.#keep(this.shelf.filter((e) => e.id !== id)))) return;
		if (this.savedId === id) this.savedId = null;
		this.#keepDraft();
	}
}
