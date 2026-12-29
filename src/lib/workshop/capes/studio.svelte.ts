import { hsvToRgb, rgbToHsv, type Hsv } from '#lib/skins/draw/color.ts';
import { History } from '#lib/skins/draw/history.ts';
import { t } from '#lib/i18n/index.svelte.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { capesApi, type SavedCape } from './api.ts';
import { between, colorsOf, hexOf, mirrored, painted, plainCape, readCape, rgbOf, sameCape, spot, type Cape } from './design.ts';
import { preset } from './presets.ts';
import type { CapeWish } from './wish.ts';

const DRAFT = 'cape-draft';
const PAPER = '#f4f1f6';

export type Tool = 'brush' | 'fill' | 'pipette';
type Work = { cape: Cape; name: string; savedId: string | null };

function readDraft(): Work {
	try {
		const raw = JSON.parse(localStorage.getItem(DRAFT) ?? 'null');
		const cape = readCape(raw?.cape);
		if (cape) return { cape, name: String(raw.name ?? '').slice(0, 32), savedId: typeof raw.savedId === 'string' ? raw.savedId : null };
	} catch {
		void 0;
	}
	return { cape: preset('cat'), name: '', savedId: null };
}

function readShelf(raw: unknown): SavedCape[] {
	if (!Array.isArray(raw)) return [];
	return raw.flatMap((x) => {
		const cape = readCape(x?.cape);
		return cape && typeof x.id === 'string' ? [{ id: x.id, name: String(x.name ?? ''), cape }] : [];
	});
}

export class CapeStudio {
	#start = readDraft();
	#history = new History<Work>();
	#steps = $state(0);
	#stroke: { before: Work; at: number } | null = null;

	cape = $state.raw<Cape>(this.#start.cape);
	name = $state(this.#start.name);
	savedId = $state<string | null>(this.#start.savedId);
	tool = $state<Tool>('brush');
	mirror = $state(false);
	color = $state.raw<Hsv>(rgbToHsv(rgbOf('#ec7fab')));
	shelf = $state.raw<SavedCape[]>([]);
	shelfReady = $state(false);
	error = $state<string | null>(null);

	readonly paint = $derived(hexOf(hsvToRgb(this.color)));
	readonly colors = $derived(colorsOf(this.cape));
	readonly canUndo = $derived(this.#steps >= 0 && this.#history.canUndo);
	readonly canRedo = $derived(this.#steps >= 0 && this.#history.canRedo);
	readonly title = $derived(this.name.trim() || t('capes.mine'));
	readonly saved = $derived(this.shelf.find((c) => c.id === this.savedId) ?? null);
	readonly fresh = $derived(!!this.saved && sameCape(this.saved.cape, this.cape) && this.saved.name === this.title);

	async open() {
		if (this.shelfReady) return;
		try {
			this.shelf = readShelf(await capesApi.shelf());
			this.shelfReady = true;
		} catch (e) {
			this.error = errorText(e);
		}
	}

	get #work(): Work {
		return { cape: this.cape, name: this.name, savedId: this.savedId };
	}

	#settle() {
		this.#steps += 1;
		try {
			localStorage.setItem(DRAFT, JSON.stringify(this.#work));
		} catch {
			void 0;
		}
	}

	#both(cells: number[]): number[] {
		return this.mirror ? [...cells, ...cells.map(mirrored)] : cells;
	}

	press(cell: number) {
		if (this.tool === 'pipette') {
			this.take(this.cape[cell]);
			this.tool = 'brush';
			return;
		}
		if (this.tool === 'fill') {
			const cells = this.mirror ? [...spot(this.cape, cell), ...spot(this.cape, mirrored(cell))] : spot(this.cape, cell);
			this.#replace({ ...this.#work, cape: painted(this.cape, cells, this.paint) });
			return;
		}
		this.#stroke = { before: this.#work, at: cell };
		this.cape = painted(this.cape, this.#both([cell]), this.paint);
	}

	drag(cell: number) {
		if (!this.#stroke || cell === this.#stroke.at) return;
		this.cape = painted(this.cape, this.#both(between(this.#stroke.at, cell)), this.paint);
		this.#stroke.at = cell;
	}

	lift() {
		const stroke = this.#stroke;
		this.#stroke = null;
		if (!stroke || sameCape(stroke.before.cape, this.cape)) return;
		this.#history.push(stroke.before);
		this.#settle();
	}

	take(color: string) {
		this.color = rgbToHsv(rgbOf(color));
	}

	#show({ cape, name, savedId }: Work) {
		this.cape = cape;
		this.name = name;
		this.savedId = savedId;
		this.#settle();
	}

	#replace(work: Work) {
		this.lift();
		if (sameCape(work.cape, this.cape) && work.savedId === this.savedId) return;
		this.#history.push(this.#work);
		this.#show(work);
	}

	undo() {
		this.lift();
		const before = this.#history.undo(this.#work);
		if (before) this.#show(before);
	}

	redo() {
		this.lift();
		const after = this.#history.redo(this.#work);
		if (after) this.#show(after);
	}

	rename(name: string) {
		this.name = name;
		this.#settle();
	}

	wear(cape: Cape) {
		this.#replace({ cape, name: '', savedId: null });
	}

	grant(wish: CapeWish) {
		if ('saved' in wish) this.resume(wish.saved);
		else if ('cape' in wish) this.wear(wish.cape);
		else this.begin();
	}

	begin() {
		this.wear(plainCape(PAPER));
	}

	resume({ cape, name, id }: SavedCape) {
		this.#replace({ cape, name, savedId: id });
	}

	async #keep(shelf: SavedCape[]): Promise<boolean> {
		this.error = null;
		await this.open();
		if (!this.shelfReady) return false;
		try {
			await capesApi.keepShelf(shelf);
			this.shelf = shelf;
			return true;
		} catch (e) {
			this.error = errorText(e);
			return false;
		}
	}

	async save() {
		this.lift();
		await this.open();
		const own = this.saved;
		const next = { id: own?.id ?? crypto.randomUUID(), name: this.title, cape: this.cape };
		const shelf = own ? this.shelf.map((c) => (c.id === own.id ? next : c)) : [next, ...this.shelf];
		if (!(await this.#keep(shelf))) return;
		this.name = next.name;
		this.savedId = next.id;
		this.#settle();
	}

	async forget(id: string) {
		if (!(await this.#keep(this.shelf.filter((c) => c.id !== id)))) return;
		if (this.savedId === id) this.savedId = null;
		this.#settle();
	}
}
