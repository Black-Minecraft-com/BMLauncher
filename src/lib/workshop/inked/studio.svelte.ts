import { i18n, t } from '#lib/i18n/index.svelte.ts';
import { History } from '#lib/skins/draw/history.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { openVersion } from '../opening.ts';
import { inkedApi, type SavedText, type TextKit } from './api.ts';
import { learn, readFace } from './face.ts';
import { wrapped, type Face } from './glyphs.ts';
import { cleanText, dyed, flatText, lettersOf, MOST_STOPS, readInked, rowsOf, sameInked, shortText, tidyRows, STYLES, type Chunk, type Inked, type Style } from './ink.ts';
import { INKS } from './presets.ts';
import { shuffledStops } from './shuffle.ts';
import { knowsHex, namesItems, SIGN_LINES, SIGN_WIDE, type Host, type View } from './write.ts';

export const PLACES = ['chat', 'sign', 'item', 'server', 'motd'] as const;
export type Place = (typeof PLACES)[number];
export type Full = 'row' | 'place';

export const VIEWS: readonly { id: View; name: string }[] = [
	{ id: 'hash', name: '&#RRGGBB, EssentialsX' },
	{ id: 'mini', name: 'MiniMessage, Paper' },
	{ id: 'spigot', name: '&x&R&R&G&G&B&B, Spigot' },
	{ id: 'codes', name: '&0–&f' }
];

export const CHAT_WIDE = 320;
export const MOTD_WIDE = 271;
export const MOTD_LINES = 2;

const MOST: Record<Place, number> = { chat: CHAT_WIDE, server: CHAT_WIDE, sign: SIGN_WIDE, item: Infinity, motd: MOTD_WIDE };
const DRAFT = 'inked-draft';
const VERSION = 'banner-version';
const TOGETHER = 900;

type Work = { design: Inked; savedId: string | null };
type Desk = Work & { place: Place; item: string; view: View; host: Host };

function readDesk(): Desk {
	let raw: Record<string, unknown> | null = null;
	try {
		raw = JSON.parse(localStorage.getItem(DRAFT) ?? 'null');
	} catch {
		void 0;
	}
	return {
		design: readInked(raw?.design) ?? { text: t('ink.example'), stops: [...INKS[0].stops], styles: [] },
		savedId: typeof raw?.savedId === 'string' ? raw.savedId : null,
		place: PLACES.find((p) => p === raw?.place) ?? 'chat',
		item: typeof raw?.item === 'string' ? raw.item : 'diamond_sword',
		view: VIEWS.find((v) => v.id === raw?.view)?.id ?? 'hash',
		host: raw?.host === 'paper' ? 'paper' : 'plain'
	};
}

function readShelf(raw: unknown): SavedText[] {
	if (!Array.isArray(raw)) return [];
	return raw.flatMap((x) => {
		const design = readInked(x?.design);
		return design && typeof x.id === 'string' ? [{ id: x.id, design }] : [];
	});
}

export class InkStudio {
	#start = readDesk();
	#history = new History<Work>();
	#steps = $state(0);
	#ask = 0;
	#busy: { key: string; at: number } | null = null;
	#learned = $state(0);

	design = $state.raw<Inked>(this.#start.design);
	savedId = $state<string | null>(this.#start.savedId);
	place = $state<Place>(this.#start.place);
	itemId = $state(this.#start.item);
	view = $state<View>(this.#start.view);
	host = $state<Host>(this.#start.host);
	picked = $state(0);
	full = $state<Full | null>(null);
	versions = $state.raw<string[]>([]);
	version = $state<string | null>(null);
	kit = $state.raw<TextKit | null>(null);
	face = $state.raw<Face | null>(null);
	shelf = $state.raw<SavedText[]>([]);
	shelfReady = $state(false);
	loading = $state(true);
	error = $state<string | null>(null);

	readonly canUndo = $derived(this.#steps >= 0 && this.#history.canUndo);
	readonly canRedo = $derived(this.#steps >= 0 && this.#history.canRedo);
	readonly learned = $derived(this.#learned);
	readonly saved = $derived(this.shelf.find((s) => s.id === this.savedId) ?? null);
	readonly fresh = $derived(!!this.saved && sameInked(this.saved.design, this.design));
	readonly empty = $derived(!this.design.text.trim());
	readonly stop = $derived(Math.min(this.picked, this.design.stops.length - 1));
	readonly item = $derived(this.kit?.items.find((i) => i.id === this.itemId) ?? this.kit?.items[0] ?? null);
	readonly hex = $derived(!!this.kit && knowsHex(this.kit));
	readonly views = $derived(this.hex ? VIEWS : VIEWS.filter((v) => v.id === 'codes'));
	readonly spoken = $derived<View>(this.hex ? this.view : 'codes');
	readonly hosted = $derived<Host>(this.hex ? this.host : 'plain');
	readonly sixteen = $derived(!this.hex || (this.place === 'motd' && this.host === 'plain') || (this.place === 'server' && this.view === 'codes'));
	readonly unnamed = $derived(this.place === 'item' && !!this.kit && !namesItems(this.kit));
	readonly tall = $derived(this.place === 'sign' ? SIGN_LINES : this.place === 'motd' ? MOTD_LINES : 1);
	readonly #poured = $derived(this.tall > 1 ? rowsOf(this.design.text).flatMap((row) => this.#pour(row)) : [shortText(flatText(this.design.text))]);
	readonly rows = $derived(this.#poured.slice(0, this.tall));
	readonly fields = $derived(Array.from({ length: this.tall }, (_, i) => this.rows[i] ?? ''));
	readonly fills = $derived(this.fields.map((row) => Math.min(1, this.#wide(row) / MOST[this.place])));
	readonly units = $derived(this.rows.flatMap(lettersOf));
	readonly lines = $derived(this.dyedLines(1));
	readonly spills = $derived(this.#poured.length > this.tall);

	#wide(text: string): number {
		void this.#learned;
		return this.face?.wide(text, this.design.styles.includes('bold')) ?? 0;
	}

	#pour(row: string): string[] {
		const lines = wrapped(lettersOf(row), MOST[this.place], (text) => this.#wide(text)).map((line) => line.join(''));
		return lines.length > 1 ? lines.map((line) => line.trimEnd()) : lines;
	}

	dyedLines(step: number): Chunk[][] {
		const { face, units, sixteen, place } = this;
		if (!face) return [];
		if (this.tall > 1) return this.dyedRows(step);
		let at = 0;
		return wrapped(units, MOST[place], (text) => this.#wide(text)).map((line) => {
			while (line.length && units[at] === ' ' && line[0] !== ' ') at++;
			const chunks = dyed(line, this.design.stops, { step, sixteen }, at, units.length);
			at += line.length;
			return chunks;
		});
	}

	dyedRows(step: number): Chunk[][] {
		let from = 0;
		return this.rows.map((row) => {
			const letters = lettersOf(row);
			const chunks = dyed(letters, this.design.stops, { step, sixteen: this.sixteen }, from, this.units.length);
			from += letters.length;
			return chunks;
		});
	}

	async open() {
		this.loading = true;
		this.error = null;
		try {
			this.versions = await openVersion({
				last: localStorage.getItem(VERSION),
				versions: inkedApi.versions,
				current: () => this.kit && this.version,
				use: (version, early) => this.use(version, early)
			});
			if (!this.versions.length) this.version = this.kit = this.face = null;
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
			this.shelf = readShelf(await inkedApi.shelf());
			this.shelfReady = true;
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async use(version: string, early = false) {
		const ask = ++this.#ask;
		this.error = null;
		try {
			const kit = await inkedApi.kit(version, i18n.locale);
			const face = await readFace(kit);
			if (ask !== this.#ask) return;
			this.version = version;
			if (!this.versions.length) this.versions = [version];
			this.kit = kit;
			this.face = face;
			localStorage.setItem(VERSION, version);
		} catch (e) {
			if (ask === this.#ask && !early) this.error = errorText(e);
		}
	}

	async learn(text: string) {
		const { face, version } = this;
		if (!face || !version) return;
		try {
			if (await learn(face, version, text)) this.#learned += 1;
		} catch (e) {
			this.error = errorText(e);
		}
	}

	get #work(): Work {
		return { design: this.design, savedId: this.savedId };
	}

	#set({ design, savedId }: Work) {
		this.design = design;
		this.savedId = savedId;
		this.#steps += 1;
		this.keepDesk();
	}

	#change(design: Inked, key = '', savedId = this.savedId) {
		if (sameInked(design, this.design) && savedId === this.savedId) return;
		const now = Date.now();
		if (!key || this.#busy?.key !== key || now - this.#busy.at > TOGETHER) this.#history.push(this.#work);
		this.#busy = key ? { key, at: now } : null;
		this.#set({ design, savedId });
	}

	keepDesk() {
		const { place, itemId: item, view, host } = this;
		try {
			localStorage.setItem(DRAFT, JSON.stringify({ ...this.#work, place, item, view, host }));
		} catch {
			void 0;
		}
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

	go(place: Place) {
		this.place = place;
		this.full = null;
		this.keepDesk();
	}

	write(raw: string, row = 0): boolean {
		if (this.tall > 1) {
			const text = cleanText(raw);
			if (this.#wide(text) > MOST[this.place] && this.#wide(text) > this.#wide(this.fields[row])) {
				this.full = row + 1 < this.tall ? 'row' : 'place';
				return false;
			}
			this.#change({ ...this.design, text: tidyRows(this.fields.with(row, text)) }, `text-${row}`);
		} else this.#change({ ...this.design, text: shortText(raw) }, 'text-0');
		this.full = null;
		return true;
	}

	paste(raw: string, row: number): number {
		const fresh = raw.split(/\r?\n/).flatMap((line) => this.#pour(cleanText(line)));
		const next = [...this.fields];
		let at = row;
		next[at] = fresh[0];
		while (at + 1 < fresh.length + row && at + 1 < this.tall && !next[at + 1].trim()) next[++at] = fresh[at - row];
		this.full = at - row + 1 < fresh.length ? 'place' : null;
		this.#change({ ...this.design, text: tidyRows(next) });
		return at;
	}

	toggle(style: Style) {
		const { styles } = this.design;
		this.#change({ ...this.design, styles: STYLES.filter((s) => (s === style ? !styles.includes(s) : styles.includes(s))) });
	}

	paint(color: string) {
		this.#change({ ...this.design, stops: this.design.stops.map((s, i) => (i === this.stop ? color : s)) }, `stop-${this.stop}`);
	}

	addStop() {
		const { stops } = this.design;
		if (stops.length >= MOST_STOPS) return;
		this.#change({ ...this.design, stops: [...stops, shuffledStops(stops)[0]] });
		this.picked = stops.length;
	}

	dropStop() {
		const { stops } = this.design;
		if (stops.length < 2) return;
		const at = this.stop;
		this.#change({ ...this.design, stops: stops.filter((_, i) => i !== at) });
		this.picked = Math.max(0, at - 1);
	}

	turn() {
		this.#change({ ...this.design, stops: this.design.stops.toReversed() });
	}

	wear(stops: readonly string[]) {
		this.picked = 0;
		this.#change({ ...this.design, stops: [...stops] });
	}

	shuffle() {
		this.wear(shuffledStops(this.design.stops));
	}

	begin() {
		this.picked = 0;
		this.#change({ text: '', stops: [...INKS[0].stops], styles: [] }, '', null);
	}

	resume({ design, id }: SavedText) {
		this.picked = 0;
		this.#change(design, '', id);
	}

	async #keep(shelf: SavedText[]): Promise<boolean> {
		await this.#openShelf();
		if (!this.shelfReady) return false;
		this.error = null;
		try {
			await inkedApi.keepShelf(shelf);
			this.shelf = shelf;
			return true;
		} catch (e) {
			this.error = errorText(e);
			return false;
		}
	}

	async save() {
		if (this.empty) return;
		await this.#openShelf();
		const own = this.saved;
		const next = { id: own?.id ?? crypto.randomUUID(), design: this.design };
		if (!(await this.#keep(own ? this.shelf.map((s) => (s.id === own.id ? next : s)) : [next, ...this.shelf]))) return;
		this.savedId = next.id;
		this.keepDesk();
	}

	async forget(id: string) {
		if (!(await this.#keep(this.shelf.filter((s) => s.id !== id)))) return;
		if (this.savedId === id) this.savedId = null;
		this.keepDesk();
	}
}
