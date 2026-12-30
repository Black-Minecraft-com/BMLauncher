import { SvelteMap } from 'svelte/reactivity';
import { i18n, t } from '#lib/i18n/index.svelte.ts';
import { History } from '#lib/skins/draw/history.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { gearApi, type GearKit, type SavedKit } from '../gear/api.ts';
import { bare, isDyed, placeOf, sheltered, SLOTS, suits, type Kit, type Piece, type Slot } from '../gear/design.ts';
import { readShelf as readKits, Things } from '../gear/studio.svelte.ts';
import { openVersion } from '../opening.ts';
import { Icons } from '../recipes/icons.ts';
import { Solids } from '../recipes/solid.ts';
import { bossesApi, type BossKit, type Entry } from './api.ts';
import { BARS, MOST_DROPS, NAME, POWERS, readBoss, sameBoss, wornBy, type Boss, type Power } from './design.ts';
import { MOBS, mobOf } from './mobs.ts';
import { canGrow } from './pack.ts';
import { PRESETS } from './presets.ts';

const DRAFT = 'boss-draft';
const VERSION = 'boss-version';
const BIG = 6;
const CHARMS = ['protection', 'sharpness', 'quick_charge', 'impaling', 'punch', 'thorns'];

type Work = { boss: Boss; name: string; savedId: string | null };
export type Say = 'start' | 'size' | 'giant' | 'old' | 'health' | 'lives' | 'hit' | 'speed' | 'gear' | 'bare' | 'glow' | 'drops' | 'many' | 'altar' | 'warden' | Power;

function readDraft(): Work {
	try {
		const raw = JSON.parse(localStorage.getItem(DRAFT) ?? 'null');
		const boss = readBoss(raw?.boss);
		if (boss) return { boss, name: String(raw.name ?? '').slice(0, NAME), savedId: typeof raw.savedId === 'string' ? raw.savedId : null };
	} catch {
		void 0;
	}
	return { boss: PRESETS[0].boss, name: t('bosses.ready.grave'), savedId: null };
}

export function readEntries(raw: unknown): Entry[] {
	const list = Array.isArray(raw) ? raw : (raw as { entries?: unknown } | null)?.entries;
	if (!Array.isArray(list)) return [];
	return list.flatMap((x) => {
		const boss = readBoss(x?.boss);
		return boss && typeof x.id === 'string' ? [{ id: x.id, name: String(x.name ?? '').slice(0, NAME), boss }] : [];
	});
}

export class BossStudio {
	#start = readDraft();
	#history = new History<Work>();
	#steps = $state(0);
	#ask = 0;
	#sliding = false;
	#icons: Icons | null = null;
	#drawn = new SvelteMap<string, string>();

	boss = $state.raw<Boss>(this.#start.boss);
	name = $state(this.#start.name);
	savedId = $state<string | null>(this.#start.savedId);
	slot = $state<Slot>('head');
	says = $state<Say>('start');
	versions = $state.raw<string[]>([]);
	version = $state<string | null>(null);
	kit = $state.raw<BossKit | null>(null);
	gear = $state.raw<GearKit | null>(null);
	solids = $state.raw<Solids | null>(null);
	kits = $state.raw<SavedKit[]>([]);
	shelf = $state.raw<Entry[]>([]);
	shelfReady = $state(false);
	loading = $state(true);
	error = $state<string | null>(null);

	readonly things = $derived(new Things(this.gear));
	readonly mobs = $derived(MOBS.filter((m) => this.kit?.mobs[m.id]));
	readonly mob = $derived(mobOf(this.kit && !this.kit.mobs[this.boss.mob] ? 'zombie' : this.boss.mob));
	readonly live = $derived<Boss>(this.mob.id === this.boss.mob ? this.boss : { ...this.boss, mob: this.mob.id });
	readonly grows = $derived(!!this.kit && canGrow(this.kit));
	readonly size = $derived(this.grows ? this.boss.size : 1);
	readonly slots = $derived(SLOTS.filter((s) => (s === 'hand' || s === 'off' ? this.mob.holds : this.mob.wears)));
	readonly at = $derived(this.slots.includes(this.slot) ? this.slot : (this.slots[0] ?? 'head'));
	readonly piece = $derived(this.boss.gear[this.at]);
	readonly worn = $derived(this.#fit(wornBy(this.mob, this.boss.gear)));
	readonly choices = $derived(this.gear?.things.filter((x) => x.slot === placeOf(this.at) && x.id !== 'elytra') ?? []);
	readonly loot = $derived(new Map(this.kit?.loot.map((x) => [x.id, x]) ?? []));
	readonly drops = $derived(this.boss.drops.filter((d) => this.loot.has(d.id)));
	readonly altar = $derived(this.loot.get(this.boss.altar) ?? this.kit?.loot[0] ?? null);
	readonly presets = $derived(PRESETS.filter(({ boss }) => this.kit?.mobs[boss.mob]));
	readonly canUndo = $derived(this.#steps >= 0 && this.#history.canUndo);
	readonly canRedo = $derived(this.#steps >= 0 && this.#history.canRedo);
	readonly title = $derived(this.name.trim() || this.kit?.mobs[this.mob.id]?.name || t('bosses.mine'));
	readonly saved = $derived(this.shelf.find((e) => e.id === this.savedId) ?? null);
	readonly fresh = $derived(!!this.saved && sameBoss(this.saved.boss, this.boss) && this.saved.name === this.title);

	#fit(kit: Kit): Kit {
		const { gear, things } = this;
		return Object.fromEntries(SLOTS.map((slot) => [slot, gear && kit[slot] && things.has(kit[slot].id) ? sheltered(gear, kit[slot]) : null])) as Kit;
	}

	ready(entry: Entry): Entry {
		const boss = entry.boss;
		const known = (id: string) => this.loot.has(id);
		return { ...entry, boss: { ...boss, gear: this.#fit(boss.gear), drops: boss.drops.filter((d) => known(d.id)), altar: known(boss.altar) ? boss.altar : (this.altar?.id ?? boss.altar) } };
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
				versions: bossesApi.versions,
				current: () => this.kit && this.version,
				use: (version) => this.use(version)
			});
			if (!this.versions.length) this.version = this.kit = this.gear = null;
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.loading = false;
		}
		await this.#openShelf();
		this.kits = readKits(await gearApi.shelf().catch(() => []));
	}

	async #openShelf() {
		if (this.shelfReady) return;
		try {
			this.shelf = readEntries(await bossesApi.shelf());
			this.shelfReady = true;
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async use(version: string) {
		const ask = ++this.#ask;
		this.error = null;
		try {
			const [kit, gear] = await Promise.all([bossesApi.kit(version, i18n.locale), gearApi.kit(version, i18n.locale)]);
			if (ask !== this.#ask) return;
			this.dispose();
			this.solids = new Solids(gear);
			this.gear = gear;
			this.#icons = new Icons(this.solids, this.things);
			this.version = version;
			this.kit = kit;
			this.loading = false;
			this.says = canGrow(kit) ? 'start' : 'old';
			localStorage.setItem(VERSION, version);
		} catch (e) {
			if (ask === this.#ask && this.versions.length) this.error = errorText(e);
		}
	}

	dispose() {
		this.#icons?.dispose();
		this.solids?.dispose();
		this.#icons = null;
		this.solids = null;
		this.#drawn.clear();
	}

	get #work(): Work {
		return { boss: this.boss, name: this.name, savedId: this.savedId };
	}

	#show({ boss, name, savedId }: Work) {
		this.boss = boss;
		this.name = name;
		this.savedId = savedId;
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

	#replace(work: Work) {
		if (sameBoss(work.boss, this.boss) && work.savedId === this.savedId && work.name === this.name) return;
		this.#history.push(this.#work);
		this.#show(work);
	}

	change(part: Partial<Boss>, says: Say) {
		this.says = says;
		this.#replace({ ...this.#work, boss: { ...this.live, ...part } });
	}

	slide(part: Partial<Boss>, says: Say) {
		if (!this.#sliding) this.#history.push(this.#work);
		this.#sliding = true;
		this.says = says;
		this.#show({ ...this.#work, boss: { ...this.live, ...part } });
	}

	rest() {
		this.#sliding = false;
	}

	grow(size: number) {
		this.slide({ size }, size >= BIG ? 'giant' : 'size');
	}

	become(id: string) {
		const mob = mobOf(id);
		if (!this.savedId && PRESETS.some((p) => this.name === t(`bosses.ready.${p.id}`))) this.name = '';
		const old = this.mob.weapon;
		const hand = this.boss.gear.hand;
		const kept = hand && hand.id !== old;
		const gear = { ...this.boss.gear, hand: kept ? hand : mob.weapon && this.things.has(mob.weapon) ? bare(mob.weapon) : null };
		this.change({ mob: id, gear }, id === 'warden' ? 'warden' : mob.wears || mob.holds ? 'start' : 'bare');
	}

	put(id: string | null) {
		const { at, piece } = this;
		const next = id === null ? null : { ...bare(id), dye: isDyed(id) ? (piece?.dye ?? null) : null, charms: piece && Object.keys(piece.charms).length ? this.#strong(id) : {} };
		this.#gear({ [at]: next });
	}

	#gear(part: Partial<Kit>) {
		this.change({ gear: { ...this.boss.gear, ...part } }, 'gear');
	}

	dye(hex: string) {
		const { gear } = this.boss;
		this.#gear(Object.fromEntries(this.slots.flatMap((s) => (gear[s] && isDyed(gear[s].id) ? [[s, { ...gear[s], dye: hex }]] : []))));
	}

	#strong(id: string): Record<string, number> {
		return Object.fromEntries(this.gear?.charms.filter((c) => CHARMS.includes(c.id) && suits(c, id)).map((c) => [c.id, c.most]) ?? []);
	}

	readonly enchanted = $derived(SLOTS.some((s) => this.worn[s] && Object.keys(this.worn[s].charms).length));

	enchant(on: boolean) {
		const { gear } = this.boss;
		const next = (p: Piece | null) => p && { ...p, charms: on ? { ...this.#strong(p.id), ...p.charms } : {} };
		this.#gear(Object.fromEntries(SLOTS.map((s) => [s, next(gear[s])])));
	}

	wearKit(kit: Kit) {
		this.#gear(kit);
	}

	bar(id: string) {
		this.change({ bar: id, ink: BARS[id] }, 'glow');
	}

	power(id: Power, on: boolean) {
		this.change({ powers: POWERS.filter((p) => (p === id ? on : this.boss.powers.includes(p))) }, on ? id : 'start');
	}

	drop(id: string) {
		const { drops } = this;
		if (drops.some((d) => d.id === id)) return this.change({ drops: drops.filter((d) => d.id !== id) }, 'drops');
		if (drops.length >= MOST_DROPS) return void (this.says = 'many');
		this.change({ drops: [...drops, { id, count: 1 }] }, 'drops');
	}

	count(id: string, count: number) {
		this.change({ drops: this.drops.map((d) => (d.id === id ? { id, count } : d)) }, 'drops');
	}

	undo() {
		const before = this.#history.undo(this.#work);
		if (before) this.#show(before);
	}

	redo() {
		const after = this.#history.redo(this.#work);
		if (after) this.#show(after);
	}

	rename(name: string) {
		this.name = name;
		this.#keepDraft();
	}

	take(id: string, boss: Boss) {
		this.says = 'start';
		this.#replace({ boss, name: t(`bosses.ready.${id}`), savedId: null });
	}

	resume({ boss, name, id }: Entry) {
		this.says = 'start';
		this.#replace({ boss, name, savedId: id });
	}

	async #keep(shelf: Entry[]): Promise<boolean> {
		this.error = null;
		await this.#openShelf();
		if (!this.shelfReady) return false;
		try {
			await bossesApi.keepShelf(shelf);
			this.shelf = shelf;
			return true;
		} catch (e) {
			this.error = errorText(e);
			return false;
		}
	}

	async save(): Promise<Entry | null> {
		await this.#openShelf();
		const own = this.saved;
		const next: Entry = { id: own?.id ?? crypto.randomUUID(), name: this.title, boss: this.live };
		if (own && this.fresh) return own;
		if (!(await this.#keep(own ? this.shelf.map((e) => (e.id === own.id ? next : e)) : [next, ...this.shelf]))) return null;
		this.#show({ boss: next.boss, name: next.name, savedId: next.id });
		return next;
	}

	async forget(id: string) {
		if (!(await this.#keep(this.shelf.filter((e) => e.id !== id)))) return;
		if (this.savedId === id) this.savedId = null;
	}
}
