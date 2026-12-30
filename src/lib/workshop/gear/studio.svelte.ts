import { SvelteMap } from 'svelte/reactivity';
import { i18n } from '#lib/i18n/index.svelte.ts';
import { History } from '#lib/skins/draw/history.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { openVersion } from '../opening.ts';
import { DYES } from '../banners/dyes.ts';
import { inkedApi } from '../inked/api.ts';
import { learn, readFace } from '../inked/face.ts';
import type { Face } from '../inked/glyphs.ts';
import { Icons } from '../recipes/icons.ts';
import { Solids } from '../recipes/solid.ts';
import { armorSlots, bestCharms, presetFits, randomKit, suitPiece } from './advice.ts';
import { gearApi, type GearKit, type GearThing, type SavedKit } from './api.ts';
import { bare, emptyKit, isArmor, isDyed, MOST_COUNT, MOST_LEVEL, piecesOf, placeOf, readKit, sameKit, samePiece, sheltered, shown, snags, stacks, suitOf, SLOTS, type Kit, type Piece, type Slot } from './design.ts';
import { PRESETS } from './presets.ts';

const DRAFT = 'gear-draft';
const VERSION = 'banner-version';
const TOGETHER = 900;

type Work = { kit: Kit; savedId: string | null };

function readDraft(): Work {
	try {
		const raw = JSON.parse(localStorage.getItem(DRAFT) ?? 'null');
		const kit = readKit(raw?.kit);
		if (kit) return { kit, savedId: typeof raw.savedId === 'string' ? raw.savedId : null };
	} catch {
		void 0;
	}
	return { kit: PRESETS[0].kit, savedId: null };
}

export function readShelf(raw: unknown): SavedKit[] {
	const list = Array.isArray(raw) ? raw : (raw as { entries?: unknown } | null)?.entries;
	if (!Array.isArray(list)) return [];
	return list.flatMap((x) => {
		const kit = readKit(x?.kit);
		return kit && typeof x.id === 'string' ? [{ id: x.id, kit }] : [];
	});
}

export const iconOf = (piece: Piece): string => piece.id + (isDyed(piece.id) ? (piece.dye ?? '') : '');

export class Things {
	#map: ReadonlyMap<string, GearThing>;

	constructor(kit: GearKit | null) {
		this.#map = new Map([...(kit?.templates ?? []), ...(kit?.things ?? [])].map((x) => [x.id, x]));
	}

	has(id: string) {
		return this.#map.has(id);
	}

	get(key: string): (GearThing & { dye?: number }) | undefined {
		const [id, hex] = key.split('#');
		const thing = this.#map.get(id);
		return thing && hex ? { ...thing, id: key, dye: parseInt(hex, 16) } : thing;
	}
}

export class GearStudio {
	#start = readDraft();
	#history = new History<Work>();
	#steps = $state(0);
	#ask = 0;
	#busy: { key: string; at: number } | null = null;
	#icons: Icons | null = null;
	#drawn = new SvelteMap<string, string>();

	worn = $state.raw<Kit>(this.#start.kit);
	savedId = $state<string | null>(this.#start.savedId);
	slot = $state<Slot>('chest');
	versions = $state.raw<string[]>([]);
	version = $state<string | null>(null);
	kit = $state.raw<GearKit | null>(null);
	solids = $state.raw<Solids | null>(null);
	face = $state.raw<Face | null>(null);
	learned = $state(0);
	shelf = $state.raw<SavedKit[]>([]);
	shelfReady = $state(false);
	loading = $state(true);
	error = $state<string | null>(null);

	readonly things = $derived(new Things(this.kit));
	readonly dressed = $derived<Kit>(this.kit ? shown(this.kit, this.things, this.worn) : emptyKit());
	readonly piece = $derived(this.dressed[this.slot]);
	readonly pieces = $derived(piecesOf(this.dressed));
	readonly gone = $derived(piecesOf(this.worn).filter((p) => !this.things.has(p.id)));
	readonly snags = $derived(this.kit && this.piece ? snags(this.kit, this.piece) : []);
	readonly choices = $derived(this.kit?.things.filter((x) => x.slot === placeOf(this.slot)) ?? []);
	readonly suits = $derived(Object.keys(this.kit?.suits ?? {}).filter((s) => armorSlots.every((slot) => this.things.has(suitPiece(s, slot)))));
	readonly suit = $derived.by(() => {
		const all = armorSlots.map((slot) => this.dressed[slot] && suitOf(this.dressed[slot].id));
		return all[0] && all.every((s) => s === all[0]) ? all[0] : null;
	});
	readonly presets = $derived(this.kit ? PRESETS.filter(({ kit }) => presetFits((id) => this.things.has(id), kit)) : []);
	readonly canUndo = $derived(this.#steps >= 0 && this.#history.canUndo);
	readonly canRedo = $derived(this.#steps >= 0 && this.#history.canRedo);
	readonly saved = $derived(this.shelf.find((e) => e.id === this.savedId) ?? null);
	readonly fresh = $derived(!!this.saved && sameKit(this.saved.kit, this.worn));
	readonly empty = $derived(!this.pieces.length);
	readonly armored = $derived(armorSlots.some((slot) => this.dressed[slot] && isArmor(this.dressed[slot].id)));

	name(id: string): string {
		return this.things.get(id)?.name ?? id.replace(/_/g, ' ');
	}

	charm(id: string): string {
		return this.kit?.charms.find((c) => c.id === id)?.name ?? id.replace(/_/g, ' ');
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
				versions: gearApi.versions,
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
			this.shelf = readShelf(await gearApi.shelf());
			this.shelfReady = true;
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async use(version: string, early = false) {
		const ask = ++this.#ask;
		this.error = null;
		try {
			const kit = await gearApi.kit(version, i18n.locale);
			if (ask !== this.#ask) return;
			this.close();
			this.version = version;
			if (!this.versions.length) this.versions = [version];
			this.kit = kit;
			this.solids = new Solids(kit);
			this.#icons = new Icons(this.solids, this.things);
			localStorage.setItem(VERSION, version);
			void this.#read(version, ask);
		} catch (e) {
			if (ask === this.#ask && !early) this.error = errorText(e);
		}
	}

	async #read(version: string, ask: number) {
		try {
			const face = await readFace(await inkedApi.kit(version, i18n.locale));
			if (ask === this.#ask) this.face = face;
		} catch {
			void 0;
		}
	}

	async learn(text: string) {
		const { face, version } = this;
		if (!face || !version) return;
		try {
			if (await learn(face, version, text)) this.learned += 1;
		} catch {
			void 0;
		}
	}

	close() {
		this.#icons?.dispose();
		this.solids?.dispose();
		this.#icons = null;
		this.solids = null;
		this.face = null;
		this.#drawn.clear();
	}

	get #work(): Work {
		return { kit: this.worn, savedId: this.savedId };
	}

	#set({ kit, savedId }: Work) {
		this.worn = kit;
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

	#change(kit: Kit, key = '', savedId = this.savedId) {
		if (sameKit(kit, this.worn) && savedId === this.savedId) return;
		const now = Date.now();
		if (!key || this.#busy?.key !== key || now - this.#busy.at > TOGETHER) this.#history.push(this.#work);
		this.#busy = key ? { key, at: now } : null;
		this.#set({ kit, savedId });
	}

	undo() {
		const before = this.#history.undo(this.#work);
		this.#busy = null;
		if (before) this.#set(before);
	}

	redo() {
		const after = this.#history.redo(this.#work);
		this.#busy = null;
		if (after) this.#set(after);
	}

	edit(patch: Partial<Piece>, key = '') {
		const { piece, slot } = this;
		if (!piece) return;
		const next = { ...piece, ...patch };
		if (!samePiece(next, piece)) this.#change({ ...this.worn, [slot]: next }, key && `${slot}-${key}`);
	}

	#dressed(id: string, old: Piece | null): Piece {
		const next: Piece = old ? { ...old, id } : bare(id);
		return this.kit ? { ...sheltered(this.kit, next), count: stacks(id) ? next.count : 1, forever: next.forever } : next;
	}

	put(id: string | null) {
		const old = this.dressed[this.slot];
		const charms = Object.fromEntries(Object.entries(old?.charms ?? {}).filter(([c]) => id && this.kit?.charms.some((x) => x.id === c && x.fits.includes(id))));
		this.#change({ ...this.worn, [this.slot]: id && this.#dressed(id, old && { ...old, charms }) });
	}

	putSuit(suit: string) {
		this.#change({ ...this.worn, ...Object.fromEntries(armorSlots.map((slot) => [slot, this.#dressed(suitPiece(suit, slot), this.dressed[slot])])) });
	}

	level(id: string, level: number) {
		if (!this.piece || !Number.isFinite(level)) return;
		const { [id]: _, ...rest } = this.piece.charms;
		this.edit({ charms: level < 1 ? rest : { ...this.piece.charms, [id]: Math.min(MOST_LEVEL, Math.round(level)) } });
	}

	best() {
		if (this.kit && this.piece) this.edit({ charms: bestCharms(this.kit, this.piece.id) });
	}

	bestAll() {
		const { kit } = this;
		if (kit) this.#change(Object.fromEntries(SLOTS.map((slot) => [slot, this.dressed[slot] && { ...this.dressed[slot], charms: bestCharms(kit, this.dressed[slot].id) }])) as Kit);
	}

	amount(count: number) {
		if (Number.isFinite(count)) this.edit({ count: Math.max(1, Math.min(MOST_COUNT, Math.round(count))) });
	}

	lookAll() {
		const { piece } = this;
		if (!piece) return;
		const next = armorSlots.map((slot) => {
			const own = this.dressed[slot];
			return [slot, own && isArmor(own.id) ? { ...own, trim: piece.trim, dye: isDyed(own.id) && isDyed(piece.id) ? piece.dye : own.dye } : this.worn[slot]];
		});
		this.#change({ ...this.worn, ...Object.fromEntries(next) });
	}

	wear(kit: Kit) {
		this.#change(kit, '', null);
	}

	shuffle() {
		if (this.kit) this.wear(randomKit(this.kit, DYES.map((d) => `#${d.hex}`)));
	}

	begin() {
		this.#change(emptyKit(), '', null);
	}

	resume({ id, kit }: SavedKit) {
		this.#change(kit, '', id);
	}

	async #keep(shelf: SavedKit[]): Promise<boolean> {
		if (!this.shelfReady) await this.#openShelf();
		if (!this.shelfReady) return false;
		this.error = null;
		try {
			await gearApi.keepShelf(shelf);
			this.shelf = shelf;
			return true;
		} catch (e) {
			this.error = errorText(e);
			return false;
		}
	}

	async save() {
		if (!this.shelfReady) await this.#openShelf();
		const own = this.saved;
		if (own && this.fresh) return;
		const next = { id: own?.id ?? crypto.randomUUID(), kit: this.worn };
		if (!(await this.#keep(own ? this.shelf.map((e) => (e.id === own.id ? next : e)) : [next, ...this.shelf]))) return;
		this.savedId = next.id;
		this.#keepDraft();
	}

	async forget(id: string) {
		if (!(await this.#keep(this.shelf.filter((e) => e.id !== id)))) return;
		if (this.savedId === id) this.savedId = null;
		this.#keepDraft();
	}
}
