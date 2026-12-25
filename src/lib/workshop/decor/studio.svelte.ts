import { SvelteMap } from 'svelte/reactivity';
import { i18n } from '#lib/i18n/index.svelte.ts';
import { currentSkin } from '#lib/skins/current.svelte.ts';
import { History } from '#lib/skins/draw/history.ts';
import { errorText, splitVersionId } from '#lib/ui/home/describe.ts';
import { library } from '#lib/ui/library.svelte.ts';
import { openVersion } from '../opening.ts';
import { decorApi, type DecorKit, type Painting } from './api.ts';
import { drawShot, fromFile } from './canvas.ts';
import { firstWork, newShot, placesFor, readWork, shoved, type Look, type Shot, type Suit, type Work } from './design.ts';

const VERSION = 'banner-version';
const TOGETHER = 900;
const KEEP_AFTER = 700;
const MOST_FILE = 40 * 1024 * 1024;

export type Drawn = { canvas: HTMLCanvasElement; url: string; shot: Shot };
export type Mishap = 'big' | 'bad' | 'full' | null;

export class DecorStudio {
	#history = new History<Work>();
	#steps = $state(0);
	#ask = 0;
	#busy: { key: string; at: number } | null = null;
	#timer: ReturnType<typeof setTimeout> | undefined;
	#drawing = new Map<string, Shot>();

	work = $state.raw<Work>(firstWork());
	picked = $state<string | null>(null);
	drawn = new SvelteMap<string, Drawn>();
	versions = $state.raw<string[]>([]);
	version = $state<string | null>(null);
	kit = $state.raw<DecorKit | null>(null);
	shelfReady = $state(false);
	loading = $state(true);
	error = $state<string | null>(null);
	mishap = $state<Mishap>(null);

	readonly painting = $derived<Painting | null>(this.kit?.paintings.find((p) => p.id === this.picked) ?? null);
	readonly shot = $derived<Shot | null>(this.painting ? (this.work.pictures[this.painting.id] ?? null) : null);
	readonly suit = $derived<Suit>(this.work.totem.suit ?? { url: currentSkin.url, variant: currentSkin.variant });
	readonly changed = $derived(this.kit?.paintings.filter((p) => this.work.pictures[p.id]) ?? []);
	readonly gone = $derived(this.kit ? Object.keys(this.work.pictures).length - this.changed.length : 0);
	readonly empty = $derived(!this.changed.length && this.work.totem.look === 'game');
	readonly canUndo = $derived(this.#steps >= 0 && this.#history.canUndo);
	readonly canRedo = $derived(this.#steps >= 0 && this.#history.canRedo);

	async #lastPlayed(): Promise<string | null> {
		const kept = localStorage.getItem(VERSION);
		const row = library.lastPlayed;
		if (!row || this.kit) return kept;
		const { game } = splitVersionId(row.sourceVersionId);
		const known = await decorApi.versions().catch(() => []);
		return known.some((v) => v.id === game) ? game : kept;
	}

	async open() {
		this.loading = true;
		this.error = null;
		try {
			this.versions = await openVersion({
				last: await this.#lastPlayed(),
				versions: decorApi.versions,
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
			this.work = readWork(await decorApi.shelf());
			this.shelfReady = true;
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async use(version: string, early = false) {
		const ask = ++this.#ask;
		this.error = null;
		try {
			const kit = await decorApi.kit(version, i18n.locale);
			if (ask !== this.#ask) return;
			this.version = version;
			if (!this.versions.length) this.versions = [version];
			this.kit = kit;
			localStorage.setItem(VERSION, version);
		} catch (e) {
			if (ask === this.#ask && !early) this.error = errorText(e);
		}
	}

	paint() {
		for (const painting of this.changed) {
			const shot = this.work.pictures[painting.id];
			if (this.drawn.get(painting.id)?.shot === shot || this.#drawing.get(painting.id) === shot) continue;
			this.#drawing.set(painting.id, shot);
			void drawShot(shot, painting)
				.then((canvas) => {
					if (this.#drawing.get(painting.id) === shot) this.drawn.set(painting.id, { canvas, url: canvas.toDataURL(), shot });
				})
				.catch(() => undefined);
		}
	}

	artOf(painting: Painting): string {
		return (this.work.pictures[painting.id] && this.drawn.get(painting.id)?.url) || painting.art;
	}

	#set(work: Work) {
		this.work = work;
		this.#steps += 1;
		clearTimeout(this.#timer);
		this.#timer = setTimeout(() => void this.keep(), KEEP_AFTER);
	}

	async keep() {
		clearTimeout(this.#timer);
		this.#timer = undefined;
		if (!this.shelfReady) return;
		try {
			await decorApi.keepShelf([this.work]);
		} catch (e) {
			this.error = errorText(e);
		}
	}

	close() {
		if (this.#timer !== undefined) void this.keep();
	}

	#change(work: Work, key = '') {
		if (!this.shelfReady) return;
		const now = Date.now();
		if (!key || this.#busy?.key !== key || now - this.#busy.at > TOGETHER) this.#history.push(this.work);
		this.#busy = key ? { key, at: now } : null;
		this.#set(work);
	}

	undo() {
		const before = this.#history.undo(this.work);
		this.#busy = null;
		if (before) this.#set(before);
	}

	redo() {
		const after = this.#history.redo(this.work);
		this.#busy = null;
		if (after) this.#set(after);
	}

	look(look: Look) {
		if (look !== this.work.totem.look) this.#change({ ...this.work, totem: { ...this.work.totem, look } });
	}

	wear(suit: Suit | null) {
		const { totem } = this.work;
		this.#change({ ...this.work, totem: { look: totem.look === 'game' ? 'doll' : totem.look, suit } });
	}

	edit(patch: Partial<Shot>, key = '') {
		const { painting, shot } = this;
		if (painting && shot) this.#change({ ...this.work, pictures: { ...this.work.pictures, [painting.id]: { ...shot, ...patch } } }, key && `${painting.id}-${key}`);
	}

	shove(dx: number, dy: number) {
		const { painting, shot } = this;
		if (!painting || !shot) return;
		const { x, y } = shoved(shot, painting.wide / painting.high, dx, dy);
		this.edit({ x, y }, 'shove');
	}

	restore() {
		if (!this.painting || !this.shot) return;
		const { [this.painting.id]: _, ...pictures } = this.work.pictures;
		this.#change({ ...this.work, pictures });
	}

	async bring(files: readonly File[]) {
		const { kit } = this;
		if (!kit || !this.shelfReady || !files.length) return;
		this.mishap = null;
		const found: { src: string; ratio: number }[] = [];
		let mishap: Mishap = null;
		for (const file of files) {
			if (file.size > MOST_FILE) {
				mishap = 'big';
				continue;
			}
			try {
				found.push(await fromFile(file));
			} catch {
				mishap = 'bad';
			}
		}
		const places = placesFor(found.map((f) => f.ratio), kit.paintings, new Set(Object.keys(this.work.pictures)), this.painting?.id ?? null);
		if (places.length < found.length) mishap ??= 'full';
		this.mishap = mishap;
		if (!places.length) return;
		const added = Object.fromEntries(places.map((id, i) => [id, newShot(found[i].src, found[i].ratio)]));
		this.#change({ ...this.work, pictures: { ...this.work.pictures, ...added } });
		this.picked = places[0];
	}
}
