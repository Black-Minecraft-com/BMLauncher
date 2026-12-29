import { History } from '#lib/skins/draw/history.ts';
import { i18n, t } from '#lib/i18n/index.svelte.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { onShelf } from '../banners/dyes.ts';
import { openVersion } from '../opening.ts';
import { fireworksApi, type FireworkKit, type SavedFirework } from './api.ts';
import { TINTS, fits, plainBurst, readFirework, sameFirework, type Burst, type Firework, type Shape } from './design.ts';
import { PRESETS } from './presets.ts';
import { shuffledFirework } from './shuffle.ts';

const DRAFT = 'firework-draft';
const VERSION = 'firework-version';

type Work = { firework: Firework; name: string; savedId: string | null };
type Say = 'start' | 'full' | 'many' | 'last' | 'shape' | 'trail' | 'twinkle' | 'fade' | 'flight';

function readDraft(): Work {
	try {
		const raw = JSON.parse(localStorage.getItem(DRAFT) ?? 'null');
		const firework = readFirework(raw?.firework);
		if (firework) return { firework, name: String(raw.name ?? '').slice(0, 32), savedId: typeof raw.savedId === 'string' ? raw.savedId : null };
	} catch {
		void 0;
	}
	return { firework: PRESETS[0].firework, name: '', savedId: null };
}

function readShelf(raw: unknown): SavedFirework[] {
	if (!Array.isArray(raw)) return [];
	return raw.flatMap((x) => {
		const firework = readFirework(x?.firework);
		return firework && typeof x.id === 'string' ? [{ id: x.id, name: String(x.name ?? ''), firework }] : [];
	});
}

export class FireworkStudio {
	#start = readDraft();
	#history = new History<Work>();
	#steps = $state(0);
	#ask = 0;

	firework = $state.raw<Firework>(this.#start.firework);
	name = $state(this.#start.name);
	savedId = $state<string | null>(this.#start.savedId);
	picked = $state(0);
	says = $state<Say>('start');
	versions = $state.raw<string[]>([]);
	version = $state<string | null>(null);
	kit = $state.raw<FireworkKit | null>(null);
	shelf = $state.raw<SavedFirework[]>([]);
	shelfReady = $state(false);
	loading = $state(true);
	error = $state<string | null>(null);

	readonly dyes = onShelf(Object.keys(TINTS));
	readonly burst = $derived(this.firework.bursts[this.picked] ?? this.firework.bursts[0]);
	readonly canUndo = $derived(this.#steps >= 0 && this.#history.canUndo);
	readonly canRedo = $derived(this.#steps >= 0 && this.#history.canRedo);
	readonly title = $derived(this.name.trim() || t('fireworks.mine'));
	readonly saved = $derived(this.shelf.find((f) => f.id === this.savedId) ?? null);
	readonly fresh = $derived(!!this.saved && sameFirework(this.saved.firework, this.firework) && this.saved.name === this.title);

	async open() {
		this.loading = true;
		this.error = null;
		try {
			this.versions = await openVersion({
				last: localStorage.getItem(VERSION),
				versions: fireworksApi.versions,
				current: () => this.kit && this.version,
				use: (version) => this.use(version)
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
			this.shelf = readShelf(await fireworksApi.shelf());
			this.shelfReady = true;
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async use(version: string) {
		const ask = ++this.#ask;
		this.error = null;
		try {
			const kit = await fireworksApi.kit(version, i18n.locale);
			if (ask !== this.#ask) return;
			this.version = version;
			this.kit = kit;
			this.loading = false;
			localStorage.setItem(VERSION, version);
		} catch (e) {
			if (ask === this.#ask && this.versions.length) this.error = errorText(e);
		}
	}

	get #work(): Work {
		return { firework: this.firework, name: this.name, savedId: this.savedId };
	}

	#show({ firework, name, savedId }: Work) {
		this.firework = firework;
		this.name = name;
		this.savedId = savedId;
		this.picked = Math.min(this.picked, firework.bursts.length - 1);
		this.#steps += 1;
		try {
			localStorage.setItem(DRAFT, JSON.stringify(this.#work));
		} catch {
			void 0;
		}
	}

	#replace(work: Work): boolean {
		if (!fits(work.firework)) return false;
		if (sameFirework(work.firework, this.firework) && work.savedId === this.savedId) return true;
		this.#history.push(this.#work);
		this.#show(work);
		return true;
	}

	#change(firework: Firework, says: Say, refused: Say) {
		this.says = this.#replace({ ...this.#work, firework }) ? says : refused;
	}

	#dress(change: Partial<Burst>, says: Say, refused: Say = 'full') {
		const { firework, picked } = this;
		this.#change({ ...firework, bursts: firework.bursts.map((b, i) => (i === picked ? { ...b, ...change } : b)) }, says, refused);
	}

	pick(at: number) {
		this.picked = at;
		this.says = 'start';
	}

	shape(shape: Shape) {
		this.#dress({ shape }, 'shape');
	}

	color(id: string) {
		const { colors } = this.burst;
		this.#dress({ colors: colors.includes(id) ? colors.filter((c) => c !== id) : [...colors, id] }, 'start', colors.length === 1 && colors[0] === id ? 'last' : 'full');
	}

	fade(id: string) {
		const { fades } = this.burst;
		this.#dress({ fades: fades.includes(id) ? fades.filter((c) => c !== id) : [...fades, id] }, 'fade');
	}

	flag(key: 'trail' | 'twinkle', on: boolean) {
		this.#dress({ [key]: on }, on ? key : 'start');
	}

	flight(flight: number) {
		this.#change({ ...this.firework, flight }, 'flight', 'many');
	}

	add() {
		const { bursts } = this.firework;
		this.#change({ ...this.firework, bursts: [...bursts, plainBurst()] }, 'start', 'many');
		if (this.firework.bursts.length > bursts.length) this.picked = bursts.length;
	}

	remove(at: number) {
		const { bursts } = this.firework;
		if (bursts.length === 1) return;
		this.#change({ ...this.firework, bursts: bursts.filter((_, i) => i !== at) }, 'start', 'many');
		if (at < this.picked || this.picked >= this.firework.bursts.length) this.picked = Math.max(0, this.picked - 1);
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
	}

	wear(firework: Firework) {
		this.picked = 0;
		this.says = 'start';
		this.#replace({ firework, name: '', savedId: null });
	}

	shuffle() {
		let next = shuffledFirework();
		while (!fits(next)) next = shuffledFirework();
		this.wear(next);
	}

	resume({ firework, name, id }: SavedFirework) {
		this.picked = 0;
		this.says = 'start';
		this.#replace({ firework, name, savedId: id });
	}

	async #keep(shelf: SavedFirework[]): Promise<boolean> {
		this.error = null;
		await this.#openShelf();
		if (!this.shelfReady) return false;
		try {
			await fireworksApi.keepShelf(shelf);
			this.shelf = shelf;
			return true;
		} catch (e) {
			this.error = errorText(e);
			return false;
		}
	}

	async save() {
		await this.#openShelf();
		const own = this.saved;
		const next = { id: own?.id ?? crypto.randomUUID(), name: this.title, firework: this.firework };
		if (!(await this.#keep(own ? this.shelf.map((f) => (f.id === own.id ? next : f)) : [next, ...this.shelf]))) return;
		this.#show({ firework: next.firework, name: next.name, savedId: next.id });
	}

	async forget(id: string) {
		if (!(await this.#keep(this.shelf.filter((f) => f.id !== id)))) return;
		if (this.savedId === id) this.savedId = null;
	}
}
