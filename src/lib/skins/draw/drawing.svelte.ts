import type { Pose } from './pose.ts';
import { t } from '#lib/i18n/index.svelte.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { skinsApi, toBase64, type SavedSkin, type Variant } from '../api.ts';
import { reshape, type Shape } from './arms.ts';
import { enliven, hsvToRgb, palette, repainter, rgbToHsv, type Rgb } from './color.ts';
import { draftPreview, readDraft, writeDraft, type Base } from './draft.ts';
import { partsIn, type Focus } from './focus.ts';
import { History, type Moment as Step } from './history.ts';
import { LiveCanvas, readSkin, toPng } from './image.ts';
import { CELLS, beneath, layoutOf, regionAt, type Layer } from './layout.ts';
import { blankPixels, flood, getPixel, line, rgbAt, samePixels, setPixel, stamp, withMirror, type Pixels, type Rgba } from './paint.ts';
import { BLANK_SKIN, blankSkin } from './prepare.ts';
import { DrawTools, type Tool } from './tools.svelte.ts';
import { NAME_MOST } from '../skinName.ts';

const SAVE_AFTER_MS = 400;
const SWATCHES = 9;

export type DraftState = 'saved' | 'saving' | 'failed';
export type Source = { name: string; url: string; variant: Variant };
export type Wish = { from: Source | null; name: string };
export type Note = { kind: Exclude<Tool, 'pipette' | 'turn'> | 'arms'; color: Rgb | null };
export type Moment = Step<Shape, Note>;
type Stroke = { before: Shape; last: number | null; done: Set<number> };

class Drawing {
	readonly tools = new DrawTools();
	readonly live = new LiveCanvas();
	open = $state(false);
	choosing = $state(false);
	wish = $state.raw<Wish | null>(null);
	flat = $state(false);
	name = $state('');
	variant = $state<Variant>('classic');
	layer = $state<Layer>('outer');
	focus = $state<Focus>('all');
	walk = $state(false);
	frozen = $state(false);
	pose: Pose | null = null;
	dressed = $state(false);
	version = $state(0);
	steps = $state(0);
	canUndo = $state(false);
	canRedo = $state(false);
	at = $state(0);
	looking = $state(false);
	wide = $state(false);
	shrunk = $state(false);
	draft = $state<DraftState>('saved');
	dirty = $state(false);
	shelved = $state(false);
	saving = $state(false);
	worn = $state(false);
	error = $state<string | null>(null);
	swatches = $state.raw<Rgb[]>([]);
	#shape: Shape = { pixels: blankPixels(), variant: 'classic', spare: null };
	#base: Base = { pixels: this.#shape.pixels, variant: 'classic' };
	#under: Base = this.#base;
	#savedId: string | null = null;
	#history = new History<Shape, Note>();
	#stroke: Stroke | null = null;
	#timer: ReturnType<typeof setTimeout> | undefined;
	#loaded = false;
	#edits = 0;

	readonly layout = $derived(layoutOf(this.variant));
	readonly parts = $derived(partsIn(this.focus));

	get stroking() {
		return !!this.#stroke;
	}

	preview(): (Source & { dirty: boolean }) | null {
		return this.#loaded ? { name: this.name, variant: this.variant, url: toPng(this.#shape.pixels), dirty: this.dirty } : draftPreview();
	}

	begin() {
		this.error = null;
		this.choosing = true;
	}

	copy(from: Source) {
		this.error = null;
		return this.want(from, t('draw.copyName', { name: from.name }));
	}

	async want(from: Source | null, name: string) {
		if (this.preview()?.dirty) this.wish = { from, name };
		else await this.#start(from, name);
	}

	async grant(known: readonly SavedSkin[], keep: boolean): Promise<SavedSkin | null> {
		const { wish } = this;
		if (!wish) return null;
		let kept: SavedSkin | null = null;
		if (keep) {
			if (await this.#load()) kept = await this.save(known);
			if (!kept) return null;
		}
		this.wish = null;
		await this.#start(wish.from, wish.name);
		return kept;
	}

	async #load(): Promise<boolean> {
		if (this.#loaded) return true;
		const d = await readDraft();
		if (!d) return false;
		this.#take(d.name, d, d.base, d.savedId);
		this.dirty = d.dirty;
		this.shelved = !d.dirty && !!d.savedId;
		return true;
	}

	async resume() {
		if (await this.#load()) this.#enter();
		else this.error = t('draw.loadFailed');
	}

	async #start(from: Source | null, name: string) {
		const variant = from?.variant ?? 'classic';
		let pixels: Pixels;
		let shrunk = false;
		try {
			if (from) ({ pixels, shrunk } = await readSkin(from.url, variant));
			else pixels = blankSkin(variant);
		} catch {
			this.error = t('draw.loadFailed');
			this.choosing = true;
			return;
		}
		this.#take(name.slice(0, NAME_MOST), { pixels, variant, spare: null }, { pixels: pixels.slice(), variant }, null);
		this.shrunk = shrunk;
		this.dirty = this.shelved = false;
		this.layer = from ? 'outer' : 'inner';
		this.focus = 'all';
		this.looking = this.tools.through = false;
		this.flat = this.walk = this.frozen = this.dressed = false;
		this.pose = null;
		this.#store();
		this.#enter();
	}

	leave() {
		this.finish();
		this.flush();
		this.open = false;
		this.flat = false;
	}

	#enter() {
		this.choosing = false;
		this.error = null;
		this.worn = false;
		this.open = true;
	}

	#take(name: string, shape: Shape, base: Base, savedId: string | null) {
		this.name = name;
		this.#shape = { pixels: shape.pixels, variant: shape.variant, spare: shape.spare };
		this.#base = this.#under = base;
		this.#savedId = savedId;
		this.#stroke = null;
		this.#history.clear();
		this.#loaded = true;
		this.steps = 0;
		this.variant = shape.variant;
		this.#show();
		this.#settle();
	}

	#show() {
		this.live.show(this.#shape.pixels);
		this.version++;
	}

	#settle() {
		this.canUndo = this.#history.canUndo;
		this.canRedo = this.#history.canRedo;
		this.at = this.#history.at;
		this.swatches = palette(this.#shape.pixels, this.layout, SWATCHES);
	}

	#touched() {
		this.#edits++;
		this.dirty = true;
		this.shelved = this.worn = false;
		this.draft = 'saving';
		clearTimeout(this.#timer);
		this.#timer = setTimeout(() => this.#store(), SAVE_AFTER_MS);
	}

	#store() {
		clearTimeout(this.#timer);
		this.#timer = undefined;
		const { name, dirty } = this;
		this.draft = writeDraft({ name, dirty, ...this.#shape, base: this.#base, savedId: this.#savedId }) ? 'saved' : 'failed';
	}

	flush() {
		if (this.#timer !== undefined) this.#store();
		this.tools.keep();
	}

	renamed(id: string, name: string) {
		if (this.#savedId === id && !this.dirty) this.name = name.slice(0, NAME_MOST);
	}

	rename(name: string) {
		this.name = name.slice(0, NAME_MOST);
		this.#touched();
	}

	#copy(): Shape {
		const { pixels, variant, spare } = this.#shape;
		return { pixels: pixels.slice(), variant, spare };
	}

	paintable(index: number): boolean {
		const region = regionAt(this.layout, index);
		return !!region && this.parts.includes(region.part);
	}

	footprint(index: number): { own: number[]; twin: number[] } {
		const { tool, size, mirror } = this.tools;
		const wide = tool === 'brush' || tool === 'eraser';
		const own = this.paintable(index) ? (wide ? stamp(this.layout, index, size) : [index]) : [];
		const twins = mirror && (wide || tool === 'fill') ? own.map((c) => this.layout.mirror[c]).filter((c) => !own.includes(c)) : [];
		return { own, twin: twins };
	}

	press(index: number) {
		if (this.#stroke || !this.paintable(index)) return;
		const { tool } = this.tools;
		if (tool === 'pipette') return this.pick(index);
		if (tool === 'fill') return this.#once(() => this.#cover(flood(this.#shape.pixels, this.layout, index)));
		if (tool === 'recolor') return this.#once(() => this.#recolor(index));
		if (tool === 'turn') return;
		this.#stroke = { before: this.#copy(), last: null, done: new Set() };
		this.drag([index]);
	}

	drag(path: readonly (number | null)[], straight = false) {
		const stroke = this.#stroke;
		if (!stroke) {
			const at = path.at(-1);
			if (this.tools.tool === 'pipette' && at != null) this.pick(at);
			return;
		}
		let changed = false;
		for (const index of path) {
			if (index !== null) {
				const { last } = stroke;
				const joined = last !== null && (straight || this.layout.regionOf[last] === this.layout.regionOf[index]);
				for (const cell of joined ? line(last, index) : [index]) {
					if (this.paintable(cell)) changed = this.#cover(stamp(this.layout, cell, this.tools.size), stroke.done) || changed;
				}
			}
			stroke.last = index;
		}
		if (changed) this.#show();
	}

	finish() {
		const stroke = this.#stroke;
		this.#stroke = null;
		if (stroke) this.#commit(stroke.before);
	}

	pick(index: number) {
		const [r, g, b, a] = getPixel(this.#shape.pixels, index);
		if (!a) return;
		this.choose([r, g, b]);
	}

	choose(color: Rgb) {
		const next = rgbToHsv(color);
		this.tools.color = next.s === 0 || next.v === 0 ? { ...next, h: this.tools.color.h } : next;
	}

	opaque(index: number): boolean {
		return this.#shape.pixels[index * 4 + 3] > 0;
	}

	#once(job: () => boolean) {
		const before = this.#copy();
		if (job()) this.#show();
		this.#commit(before);
	}

	#note(): Note | null {
		const { tool, color } = this.tools;
		if (tool === 'pipette' || tool === 'turn') return null;
		return { kind: tool, color: tool === 'eraser' ? null : hsvToRgb(color) };
	}

	#commit(before: Shape, note = this.#note()) {
		if (before.variant === this.#shape.variant && samePixels(before.pixels, this.#shape.pixels)) return;
		this.#history.push(before, note);
		this.steps++;
		this.#settle();
		this.#touched();
	}

	#cover(cells: readonly number[], done?: Set<number>): boolean {
		const { tool, mirror, lively, color } = this.tools;
		const { mirror: twin } = this.layout;
		const rgb = hsvToRgb(color);
		const erase = tool === 'eraser' ? this.#erased() : null;
		const all = new Set(mirror ? withMirror(this.layout, cells) : cells);
		let changed = false;
		for (const cell of all) {
			all.delete(cell);
			if (done?.has(cell)) continue;
			const pair = mirror && all.has(twin[cell]) ? [cell, twin[cell]] : [cell];
			const shade = lively && !erase ? enliven(rgb, Math.random) : rgb;
			for (const c of pair) {
				all.delete(c);
				done?.add(c);
				changed = setPixel(this.#shape.pixels, c, erase ? erase(c) : [...shade, 255]) || changed;
				const under = erase && this.tools.through ? beneath(this.layout, c) : null;
				if (under !== null) changed = setPixel(this.#shape.pixels, under, [...BLANK_SKIN]) || changed;
			}
		}
		return changed;
	}

	#erased(): (cell: number) => Rgba {
		if (this.tools.through) return (cell) => (regionAt(this.layout, cell)?.layer === 'inner' ? [...BLANK_SKIN] : [0, 0, 0, 0]);
		if (this.#under.variant !== this.variant) this.#under = this.#base.variant === this.variant ? this.#base : reshape({ ...this.#base, spare: null }, this.variant);
		const base = this.#under.pixels;
		return (cell) => (regionAt(this.layout, cell)?.layer === 'inner' ? getPixel(base, cell) : [0, 0, 0, 0]);
	}

	#recolor(index: number): boolean {
		const { pixels } = this.#shape;
		if (!this.opaque(index)) return false;
		const paint = repainter(rgbAt(pixels, index), hsvToRgb(this.tools.color));
		let changed = false;
		for (let i = 0; i < CELLS; i++) {
			if (!this.opaque(i) || !this.paintable(i) || (!this.flat && this.layer === 'inner' && regionAt(this.layout, i)?.layer !== 'inner')) continue;
			const next = paint(rgbAt(pixels, i));
			if (next) changed = setPixel(pixels, i, [...next, pixels[i * 4 + 3]]) || changed;
		}
		return changed;
	}

	setVariant(variant: Variant) {
		if (variant === this.variant || this.#stroke) return;
		const before = this.#copy();
		this.#put(reshape(this.#shape, variant));
		this.#commit(before, { kind: 'arms', color: null });
	}

	#put(shape: Shape) {
		this.#shape = shape;
		this.variant = shape.variant;
		this.#show();
	}

	undo() {
		this.#travel((now) => this.#history.undo(now));
	}

	redo() {
		this.#travel((now) => this.#history.redo(now));
	}

	jump(at: number) {
		this.#travel((now) => this.#history.jump(at, now));
	}

	moments(): Moment[] {
		void this.version;
		void this.at;
		void this.steps;
		return this.#history.timeline(this.#copy());
	}

	#travel(step: (now: Shape) => Shape | null) {
		if (this.#stroke) return;
		const next = step(this.#copy());
		if (!next) return;
		this.#put(next);
		this.#settle();
		this.#touched();
	}

	async toFile(): Promise<boolean> {
		if (this.saving) return false;
		this.finish();
		this.saving = true;
		this.error = null;
		try {
			await skinsApi.toFile(await toBase64(toPng(this.#shape.pixels)), this.name.trim());
			return true;
		} catch (e) {
			this.error = errorText(e);
			return false;
		} finally {
			this.saving = false;
		}
	}

	async save(known: readonly SavedSkin[]): Promise<SavedSkin | null> {
		if (this.saving) return null;
		this.finish();
		this.saving = true;
		this.error = null;
		const edits = this.#edits;
		const name = this.name.trim() || t('draw.mine');
		const { variant } = this;
		try {
			const png = await toBase64(toPng(this.#shape.pixels));
			const id = known.some((s) => s.id === this.#savedId) ? this.#savedId : null;
			const saved = id ? await skinsApi.update(id, variant, name, png) : await skinsApi.add(png, name, variant);
			this.#savedId = saved.id;
			this.dirty = edits !== this.#edits;
			this.shelved = !this.dirty;
			this.#store();
			return saved;
		} catch (e) {
			this.error = errorText(e);
			return null;
		} finally {
			this.saving = false;
		}
	}
}

export const drawing = new Drawing();
