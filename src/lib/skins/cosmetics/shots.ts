import { SkinViewer } from 'skinview3d';
import type { Variant } from '../api';
import { catalogStamp, type Cosmetic, type Outfit, type Slot } from './catalog';
import { squeeze } from '../fit';
import { Outfitter } from './outfitter';
import { warmPictures } from './model';
import { release, rig, shrink, supersample } from '../studio';
import { logUi } from '#lib/ui/uiLog.ts';
import { cacheGet, cacheHas, cachePrune, cachePut, fingerprint } from './shotCache';

const W = 200;
const H = 220;
const LOOK = 'v4';
const SHOT_RATIO = 3;
const SHOT_OUT = 2;

type View = { turn: number; zoom: number; y: number; x?: number; roll?: number };

const FRONT: View = { turn: -0.45, zoom: 1.5, y: -14 };
const LONG_HAIR: View = { turn: Math.PI - 0.7, zoom: 1.05, y: -9 };
const VIEWS: Record<Slot, View> = {
	hat: { ...FRONT, zoom: 1.1, y: -19 },
	hair: { turn: -0.85, zoom: 1.15, y: -11 },
	ears: { ...FRONT, y: -15 },
	face: { turn: -0.5, zoom: 2, y: -11 },
	shoulder: { turn: -0.2, zoom: 1.6, y: -9 },
	back: { turn: Math.PI - 0.35, zoom: 0.78, y: -3 },
	tail: { turn: Math.PI - 0.75, zoom: 1.35, y: 5 },
	wrist: { turn: 1.15, zoom: 3, y: -3.4, x: 0, roll: -Math.PI / 2 },
	aura: { turn: -0.38, zoom: 0.8, y: 0 }
};

type Booth = { viewer: SkinViewer; outfitter: Outfitter; skin?: string };

function makeBooth(still: boolean): Booth {
	const viewer = new SkinViewer({ width: W, height: H, renderPaused: true, preserveDrawingBuffer: still, pixelRatio: still ? SHOT_RATIO : 'match-device' });
	rig(viewer);
	if (!still) supersample(viewer);
	viewer.background = null;
	viewer.playerObject.skin.leftArm.rotation.z = 0.08;
	viewer.playerObject.skin.rightArm.rotation.z = -0.08;
	return { viewer, outfitter: new Outfitter(viewer.playerObject) };
}

const FIGURE: View = { turn: -0.4, zoom: 0.55, y: -4 };

function pose(booth: Booth, url: string, variant: Variant, item: Cosmetic) {
	return stand(booth, url, variant, { [item.slot]: item.id }, viewOf(item));
}

async function dressSkin(booth: Booth, url: string, variant: Variant) {
	const key = skinKey(url, variant);
	if (booth.skin === key) return;
	await booth.viewer.loadSkin(url, { model: variant === 'slim' ? 'slim' : 'default' });
	booth.skin = key;
}

async function stand(booth: Booth, url: string, variant: Variant, outfit: Outfit, view: View) {
	const { viewer, outfitter } = booth;
	viewer.playerWrapper.rotation.set(0, view.turn, view.roll ?? 0, 'ZYX');
	viewer.playerWrapper.position.x = view.x ?? 0;
	viewer.playerWrapper.position.y = view.y;
	viewer.zoom = view.zoom;
	await Promise.all([dressSkin(booth, url, variant), outfitter.wear(outfit)]);
	for (let i = 0; i < 30; i++) outfitter.update(0.05);
	if (!view.roll) room(viewer, outfitter, view.zoom, view.y);
}

function room(viewer: SkinViewer, outfitter: Outfitter, zoom: number, shift: number) {
	const solid = outfitter.items(false);
	viewer.zoom = solid ? squeeze(solid, zoom, W / H, shift) : zoom;
}

const skinKeys = new Map<string, string>();

function skinKey(url: string, variant: Variant): string {
	const own = `${variant}|${url.length}|${url.slice(-48)}`;
	let hit = skinKeys.get(own);
	if (!hit) {
		hit = `${variant}${fingerprint(url)}`;
		skinKeys.set(own, hit);
	}
	return hit;
}

const signs = new WeakMap<Cosmetic, string>();

function sign(item: Cosmetic): string {
	let hit = signs.get(item);
	if (!hit) {
		const { model, clips, frames, fps, glow, top, float, covers, hidesCape, aura, tint, dye, effect, inscription, front, strands } = item;
		hit = fingerprint(JSON.stringify([model, clips, frames, fps, glow, top, float, covers, hidesCape, aura, tint, dye, effect, inscription?.text, ...(front ? [front] : []), ...(strands ? [strands] : [])]));
		signs.set(item, hit);
	}
	return hit;
}

const COSTUME: View = { turn: -0.55, zoom: 0.95, y: -1 };

function viewOf(item: Cosmetic): View {
	if (item.front) return COSTUME;
	return item.slot === 'hair' && item.long ? LONG_HAIR : VIEWS[item.slot];
}

export type Rank = 0 | 1 | 2;

type Job = { rank: Rank; seq: number; run: () => Promise<unknown>; done: (value: unknown) => void; fail: (error: unknown) => void };

const line: Job[] = [];
let running = false;
let seq = 0;
let studio: Booth | null = null;
let holders = 0;

const BOOTH_REST_MS = 30000;

const pause = (ms: number) => new Promise((next) => setTimeout(next, ms));

function schedule<T>(rank: Rank, run: () => Promise<T>): { promise: Promise<T>; job: Job } {
	let job!: Job;
	const promise = new Promise<T>((done, fail) => {
		job = { rank, seq: seq++, run, done: done as (value: unknown) => void, fail };
	});
	line.push(job);
	void pump();
	return { promise, job };
}

function takeNext(): Job | undefined {
	let best = -1;
	for (let i = 0; i < line.length; i++) {
		if (best < 0 || line[i].rank < line[best].rank || (line[i].rank === line[best].rank && line[i].seq < line[best].seq)) best = i;
	}
	return best < 0 ? undefined : line.splice(best, 1)[0];
}

async function pump() {
	if (running) return;
	running = true;
	try {
		for (let job = takeNext(); job; job = takeNext()) {
			await pause(job.rank === 2 ? 30 : 0);
			try {
				job.done(await job.run());
			} catch (e) {
				job.fail(e);
			}
		}
	} finally {
		running = false;
	}
	if (!holders) retire();
}

let retiring: ReturnType<typeof setTimeout> | undefined;

function retire() {
	clearTimeout(retiring);
	retiring = setTimeout(() => {
		if (running || line.length || holders || !studio) return;
		studio.outfitter.dispose();
		release(studio.viewer);
		studio = null;
	}, BOOTH_REST_MS);
}

function booth(): Booth {
	studio ??= makeBooth(true);
	return studio;
}

type Entry = { promise: Promise<string>; job: Job | null; rank: Rank; cached: boolean };

function raise(entry: Entry, rank: Rank) {
	if (rank >= entry.rank) return;
	entry.rank = rank;
	if (entry.job) entry.job.rank = rank;
}

function shoot(key: string, rank: Rank, render: () => Promise<string>, finish?: (data: string) => void): Entry {
	const entry: Entry = { promise: Promise.resolve(''), job: null, rank, cached: false };
	entry.promise = cacheGet(key).then((found) => {
		if (found !== null) {
			entry.cached = true;
			return found;
		}
		const { promise, job } = schedule(entry.rank, render);
		entry.job = job;
		return promise.then((data) => {
			finish?.(data);
			void cachePut(key, `${catalogStamp()}|${LOOK}`, data);
			return data;
		});
	});
	return entry;
}

let album = { skin: '', shots: new Map<string, Entry>() };

export function portrait(url: string, variant: Variant, item: Cosmetic, rank: Rank = 0): Promise<string> {
	const skin = skinKey(url, variant);
	if (album.skin !== skin) album = { skin, shots: new Map() };
	const { shots } = album;
	const known = shots.get(item.id);
	if (known) {
		raise(known, rank);
		return known.promise;
	}
	const entry = shoot(`p|${catalogStamp()}|${LOOK}|${item.id}|${sign(item)}|${skin}`, rank, async () => {
		const stage = booth();
		await pose(stage, url, variant, item);
		stage.viewer.render();
		return shrink(stage.viewer.canvas, W * SHOT_OUT, H * SHOT_OUT).toDataURL('image/png');
	});
	entry.promise.catch(() => shots.delete(item.id));
	shots.set(item.id, entry);
	return entry.promise;
}

const KIT: View = { turn: Math.PI - 0.6, zoom: 0.9, y: -2 };

export function ensemble(url: string, variant: Variant, items: Cosmetic[], rank: Rank = 0): Promise<string> {
	const skin = skinKey(url, variant);
	if (album.skin !== skin) album = { skin, shots: new Map() };
	const { shots } = album;
	const id = `kit|${items.map((item) => item.id).join('+')}`;
	const known = shots.get(id);
	if (known) {
		raise(known, rank);
		return known.promise;
	}
	const outfit: Outfit = Object.fromEntries(items.map((item) => [item.slot, item.id]));
	const entry = shoot(`k|${catalogStamp()}|${LOOK}|${items.map((item) => `${item.id}.${sign(item)}`).join('|')}|${skin}`, rank, async () => {
		const stage = booth();
		await stand(stage, url, variant, outfit, KIT);
		stage.viewer.render();
		return shrink(stage.viewer.canvas, W * SHOT_OUT, H * SHOT_OUT).toDataURL('image/png');
	});
	entry.promise.catch(() => shots.delete(id));
	shots.set(id, entry);
	return entry.promise;
}

const EMBLEM = 160;
const emblems = new Map<string, Entry>();

function undressed({ viewer }: Booth, bare: boolean) {
	const { head, body, rightArm, leftArm, rightLeg, leftLeg } = viewer.playerObject.skin;
	for (const part of [head, body, rightArm, leftArm, rightLeg, leftLeg]) part.innerLayer.visible = part.outerLayer.visible = !bare;
}

function trimmed(source: HTMLCanvasElement): string {
	const { width, height } = source;
	const flat = document.createElement('canvas');
	flat.width = width;
	flat.height = height;
	const ink = flat.getContext('2d', { willReadFrequently: true })!;
	ink.drawImage(source, 0, 0);
	const { data } = ink.getImageData(0, 0, width, height);
	let [left, top, right, bottom] = [width, height, -1, -1];
	for (let y = 0; y < height; y++) {
		for (let x = 0; x < width; x++) {
			if (data[(y * width + x) * 4 + 3] < 24) continue;
			left = Math.min(left, x);
			right = Math.max(right, x);
			top = Math.min(top, y);
			bottom = Math.max(bottom, y);
		}
	}
	if (right < 0) throw new Error('empty');
	const [w, h] = [right - left + 1, bottom - top + 1];
	const fit = EMBLEM / Math.max(w, h);
	const out = document.createElement('canvas');
	out.width = out.height = EMBLEM;
	const pen = out.getContext('2d')!;
	pen.imageSmoothingQuality = 'high';
	pen.drawImage(flat, left, top, w, h, (EMBLEM - w * fit) / 2, (EMBLEM - h * fit) / 2, w * fit, h * fit);
	return out.toDataURL('image/png');
}

export function emblem(url: string, variant: Variant, item: Cosmetic, rank: Rank = 0): Promise<string> {
	const known = emblems.get(item.id);
	if (known) {
		raise(known, rank);
		return known.promise;
	}
	const entry = shoot(`e|${catalogStamp()}|${LOOK}|${item.id}|${sign(item)}|${variant}`, rank, async () => {
		const stage = booth();
		undressed(stage, true);
		try {
			await pose(stage, url, variant, item);
			const high = item.slot === 'hat' || item.slot === 'ears';
			stage.viewer.playerWrapper.position.y = high ? -20 : -3;
			room(stage.viewer, stage.outfitter, high ? 0.75 : 0.6, high ? -20 : -3);
			stage.viewer.render();
			return trimmed(shrink(stage.viewer.canvas, W * SHOT_OUT, H * SHOT_OUT));
		} finally {
			undressed(stage, false);
		}
	});
	entry.promise.catch(() => emblems.delete(item.id));
	emblems.set(item.id, entry);
	return entry.promise;
}

let wanted = 0;

export function figure(url: string, variant: Variant, outfit: Outfit): Promise<string | null> {
	const mine = ++wanted;
	return schedule(0, async () => {
		if (mine !== wanted) return null;
		const stage = booth();
		await stand(stage, url, variant, outfit, FIGURE);
		stage.viewer.render();
		return trimmed(shrink(stage.viewer.canvas, W * SHOT_OUT, H * SHOT_OUT));
	}).promise;
}

let mirror: Booth | null = null;
let show = 0;

export async function perform(host: HTMLElement, url: string, variant: Variant, item: Cosmetic): Promise<boolean> {
	const mine = ++show;
	mirror ??= makeBooth(false);
	const stage = mirror;
	await pose(stage, url, variant, item);
	if (mine !== show) return false;
	const { viewer, outfitter } = stage;
	viewer.setSize(host.clientWidth, host.clientHeight);
	supersample(viewer);
	host.appendChild(viewer.canvas);
	const { turn } = viewOf(item);
	let before = performance.now();
	const start = before;
	const draw = (now: number) => {
		if (mine !== show) return;
		outfitter.update(Math.min(0.1, (now - before) / 1000));
		before = now;
		viewer.playerWrapper.rotation.y = turn + Math.sin((now - start) / 1100) * 0.45;
		viewer.render();
		requestAnimationFrame(draw);
	};
	draw(before);
	return true;
}

export function curtain(host: HTMLElement) {
	if (mirror && mirror.viewer.canvas.parentElement === host) mirror.viewer.canvas.remove();
	show++;
}

export function openStudio() {
	holders++;
}

export function closeStudio() {
	show++;
	holders = Math.max(0, holders - 1);
	if (holders) return;
	mirror?.outfitter.dispose();
	if (mirror) release(mirror.viewer);
	mirror = null;
	retire();
}

export async function warmShots(url: string, variant: Variant, items: Cosmetic[]) {
	void cachePrune(`${catalogStamp()}|${LOOK}`);
	const skin = skinKey(url, variant);
	for (const item of items) {
		const wantPortrait = !(await cacheHas(`p|${catalogStamp()}|${LOOK}|${item.id}|${sign(item)}|${skin}`));
		const wantEmblem = !(await cacheHas(`e|${catalogStamp()}|${LOOK}|${item.id}|${sign(item)}|${variant}`));
		if (!wantPortrait && !wantEmblem) continue;
		warmPictures([item]);
		const jobs: Promise<unknown>[] = [];
		if (wantPortrait) jobs.push(portrait(url, variant, item, 2));
		if (wantEmblem) jobs.push(emblem(url, variant, item, 2));
		await Promise.allSettled(jobs);
	}
}

class Probe {
	private began = 0;
	private waiting = new Set<string>();
	private total = 0;
	private cached = 0;

	begin() {
		this.began = performance.now();
		this.waiting.clear();
		this.total = 0;
		this.cached = 0;
	}

	want(id: string) {
		if (!this.began) return;
		this.waiting.add(id);
		this.total++;
	}

	got(id: string) {
		if (!this.began || !this.waiting.delete(id)) return;
		if (album.shots.get(id)?.cached) this.cached++;
		if (this.waiting.size) return;
		const took = Math.round(performance.now() - this.began);
		const note = `Косметика: первый экран из ${this.total} карточек готов за ${took} мс, из кэша ${this.cached}`;
		this.began = 0;
		logUi(note);
	}
}

export const probe = new Probe();
