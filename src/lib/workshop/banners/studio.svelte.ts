import { History } from '#lib/skins/draw/history.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { i18n, t } from '#lib/i18n/index.svelte.ts';
import { openVersion } from '../opening.ts';
import { bannersApi, type BannerKit, type SavedBanner } from './api.ts';
import { inOrder } from './codes.ts';
import { MOST_LAYERS, moved, readDesign, sameDesign, strangers, type Design } from './design.ts';
import { onShelf } from './dyes.ts';
import { readCloths, type Cloths } from './pictures.ts';
import { PRESETS } from './presets.ts';
import { shuffled } from './shuffle.ts';
import type { Target } from './command.ts';

const DRAFT = 'banner-draft';
const VERSION = 'banner-version';

type Work = { design: Design; name: string; savedId: string | null };

function readDraft(): Work {
	try {
		const raw = JSON.parse(localStorage.getItem(DRAFT) ?? 'null');
		const design = readDesign(raw?.design);
		if (design) return { design, name: String(raw.name ?? '').slice(0, 32), savedId: typeof raw.savedId === 'string' ? raw.savedId : null };
	} catch {
		void 0;
	}
	return { design: PRESETS[0].design, name: '', savedId: null };
}

function readShelf(raw: unknown): SavedBanner[] {
	if (!Array.isArray(raw)) return [];
	return raw.flatMap((x) => {
		const design = readDesign(x?.design);
		return design && typeof x.id === 'string' ? [{ id: x.id, name: String(x.name ?? ''), design }] : [];
	});
}

export class BannerStudio {
	#start = readDraft();
	#history = new History<Work>();
	#steps = $state(0);
	#ask = 0;

	design = $state.raw<Design>(this.#start.design);
	name = $state(this.#start.name);
	savedId = $state<string | null>(this.#start.savedId);
	picked = $state<number | null>(null);
	brush = $state('black');
	target = $state<Target>('banner');
	versions = $state.raw<string[]>([]);
	version = $state<string | null>(null);
	kit = $state.raw<BannerKit | null>(null);
	cloths = $state.raw<Cloths | null>(null);
	shelf = $state.raw<SavedBanner[]>([]);
	shelfReady = $state(false);
	loading = $state(true);
	error = $state<string | null>(null);
	full = $state(false);

	readonly canUndo = $derived(this.#steps >= 0 && this.#history.canUndo);
	readonly canRedo = $derived(this.#steps >= 0 && this.#history.canRedo);
	readonly dyes = $derived(onShelf(this.kit?.dyes.map((d) => d.id) ?? []));
	readonly patterns = $derived(inOrder(this.kit?.patterns ?? []));
	readonly known = $derived(new Set(this.patterns.map((p) => p.id)));
	readonly strangers = $derived(this.kit ? strangers(this.design, this.kit.patterns) : []);
	readonly title = $derived(this.name.trim() || t('banners.mine'));
	readonly saved = $derived(this.shelf.find((b) => b.id === this.savedId) ?? null);
	readonly fresh = $derived(!!this.saved && sameDesign(this.saved.design, this.design) && this.saved.name === this.title);
	readonly color = $derived(this.picked === null ? this.brush : this.picked < 0 ? this.design.base : (this.design.layers[this.picked]?.color ?? this.brush));

	async open() {
		this.loading = true;
		this.error = null;
		try {
			this.versions = await openVersion({
				last: localStorage.getItem(VERSION),
				versions: bannersApi.versions,
				current: () => this.kit && this.version,
				use: (version, early) => this.use(version, early)
			});
			if (!this.versions.length) this.version = this.kit = this.cloths = null;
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
			this.shelf = readShelf(await bannersApi.shelf());
			this.shelfReady = true;
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async use(version: string, early = false) {
		const ask = ++this.#ask;
		this.error = null;
		try {
			const kit = await bannersApi.kit(version, i18n.locale);
			const cloths = await readCloths(kit);
			if (ask !== this.#ask) return;
			this.version = version;
			if (!this.versions.length) this.versions = [version];
			this.kit = kit;
			this.cloths = cloths;
			if (!kit.shield) this.target = 'banner';
			localStorage.setItem(VERSION, version);
		} catch (e) {
			if (ask === this.#ask && !early) this.error = errorText(e);
		}
	}

	get #work(): Work {
		return { design: this.design, name: this.name, savedId: this.savedId };
	}

	#set(design: Design) {
		this.design = design;
		this.#steps += 1;
		this.full = false;
		this.#keepDraft();
	}

	#change(design: Design) {
		if (sameDesign(design, this.design)) return;
		this.#history.push(this.#work);
		this.#set(design);
	}

	#replace({ design, name, savedId }: Work) {
		this.#history.push(this.#work);
		this.picked = null;
		this.name = name;
		this.savedId = savedId;
		this.#set(design);
	}

	#keepDraft() {
		try {
			localStorage.setItem(DRAFT, JSON.stringify(this.#work));
		} catch {
			void 0;
		}
	}

	rename(name: string) {
		this.name = name;
		this.#keepDraft();
	}

	undo() {
		const before = this.#history.undo(this.#work);
		if (before) this.#jump(before);
	}

	redo() {
		const after = this.#history.redo(this.#work);
		if (after) this.#jump(after);
	}

	#jump({ design, name, savedId }: Work) {
		this.picked = null;
		if (savedId !== this.savedId) {
			this.name = name;
			this.savedId = savedId;
		}
		this.#set(design);
	}

	dye(color: string) {
		const { picked, design } = this;
		if (picked !== null && picked < 0) return this.#change({ ...design, base: color });
		this.brush = color;
		if (picked === null) return;
		this.#change({ ...design, layers: design.layers.map((l, i) => (i === picked ? { ...l, color } : l)) });
	}

	add(pattern: string) {
		const { layers } = this.design;
		if (layers.length >= MOST_LAYERS) {
			this.full = true;
			return;
		}
		this.#change({ ...this.design, layers: [...layers, { pattern, color: this.brush }] });
		this.picked = null;
	}

	remove(at: number) {
		this.#change({ ...this.design, layers: this.design.layers.filter((_, i) => i !== at) });
		this.picked = null;
	}

	move(from: number, to: number) {
		const { layers } = this.design;
		if (from === to || to < 0 || to >= layers.length) return;
		this.#change({ ...this.design, layers: moved(layers, from, to) });
		if (this.picked === from) this.picked = to;
		else this.picked = null;
	}

	pick(at: number) {
		this.picked = this.picked === at ? null : at;
	}

	wear(design: Design) {
		if (sameDesign(design, this.design)) return;
		this.#replace({ design, name: '', savedId: null });
	}

	shuffle() {
		this.wear(shuffled(this.known, this.design));
	}

	begin() {
		this.#replace({ design: { base: 'white', layers: [] }, name: '', savedId: null });
	}

	resume({ design, name, id }: SavedBanner) {
		this.#replace({ design, name, savedId: id });
	}

	async #keep(shelf: SavedBanner[]): Promise<boolean> {
		if (!this.shelfReady) await this.#openShelf();
		if (!this.shelfReady) return false;
		this.error = null;
		try {
			await bannersApi.keepShelf(shelf);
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
		const next = { id: own?.id ?? crypto.randomUUID(), name: this.title, design: this.design };
		const shelf = own ? this.shelf.map((b) => (b.id === own.id ? next : b)) : [next, ...this.shelf];
		if (!(await this.#keep(shelf))) return;
		this.name = next.name;
		this.savedId = next.id;
		this.#keepDraft();
	}

	async forget(id: string) {
		if (!(await this.#keep(this.shelf.filter((b) => b.id !== id)))) return;
		if (this.savedId === id) this.savedId = null;
		this.#keepDraft();
	}
}
