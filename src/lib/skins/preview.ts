import { SkinViewer } from 'skinview3d';
import { createLife, type Life } from './life';
import { rig, shrink, supersample } from './studio';
import type { Variant } from './api';

const W = 200;
const H = 280;
const SHOT_RATIO = 3;
const SHOT_OUT = 2;

let shooter: SkinViewer | null = null;
let queue: Promise<unknown> = Promise.resolve();
const SHOTS_KEPT = 400;
const shots = new Map<string, Promise<string>>();

function model(variant: Variant) {
	return variant === 'slim' ? 'slim' : 'default';
}

function getShooter(): SkinViewer {
	if (!shooter) {
		shooter = new SkinViewer({
			width: W,
			height: H,
			preserveDrawingBuffer: true,
			renderPaused: true,
			pixelRatio: SHOT_RATIO,
			zoom: 0.7
		});
		rig(shooter);
		shooter.background = null;
		shooter.playerObject.rotation.y = -0.38;
		shooter.playerObject.skin.leftArm.rotation.z = 0.08;
		shooter.playerObject.skin.rightArm.rotation.z = -0.08;
		shooter.playerObject.skin.head.rotation.y = -0.12;
		shooter.playerObject.skin.head.rotation.x = 0.05;
	}
	return shooter;
}

export function snapshot(url: string, variant: Variant): Promise<string> {
	const key = `${variant}|${url.length > 200 ? url.slice(-160) + url.length : url}`;
	let hit = shots.get(key);
	if (!hit) {
		hit = queue.then(async () => {
			const v = getShooter();
			await v.loadSkin(url, { model: model(variant) });
			v.render();
			return shrink(v.canvas, W * SHOT_OUT, H * SHOT_OUT).toDataURL('image/png');
		});
		queue = hit.catch(() => undefined);
		shots.set(key, hit);
		hit.catch(() => shots.delete(key));
		if (shots.size > SHOTS_KEPT) shots.delete(shots.keys().next().value as string);
	}
	return hit;
}

const FADE_MS = 420;
const WIND_MAX_MS = 4200;
const POOL = 4;

type Live = {
	viewer: SkinViewer;
	life: Life;
	host: HTMLElement | null;
	token: number;
	leaving: boolean;
	fading: ReturnType<typeof setTimeout> | null;
	usedAt: number;
};

const pool: Live[] = [];

function makeLive(): Live {
	const life = createLife({ calm: true, idle: false });
	const viewer = new SkinViewer({ width: W, height: H, renderPaused: true, pixelRatio: 'match-device', zoom: 0.7 });
	rig(viewer);
	supersample(viewer);
	viewer.background = null;
	viewer.animation = life.animation;
	viewer.playerWrapper.rotation.y = -0.38;
	viewer.canvas.classList.add('skin-live');
	return { viewer, life, host: null, token: 0, leaving: false, fading: null, usedAt: 0 };
}

function takeLive(host: HTMLElement): Live {
	const mine = pool.find((l) => l.host === host);
	if (mine) return mine;
	const free = pool.find((l) => !l.host);
	if (free) return free;
	if (pool.length < POOL) {
		const l = makeLive();
		pool.push(l);
		return l;
	}
	const byAge = [...pool].sort((a, b) => a.usedAt - b.usedAt);
	const victim = byAge.find((l) => l.fading) ?? byAge.find((l) => l.leaving) ?? byAge[0];
	release(victim);
	return victim;
}

function release(l: Live) {
	l.token++;
	if (l.fading) clearTimeout(l.fading);
	l.fading = null;
	l.leaving = false;
	l.viewer.renderPaused = true;
	l.life.forget();
	l.life.wind();
	l.life.unpark();
	l.viewer.canvas.remove();
	l.viewer.canvas.classList.remove('skin-live--on');
	l.host = null;
}

function fit(viewer: SkinViewer, host: HTMLElement) {
	const w = Math.round(host.clientWidth);
	const h = Math.round(host.clientHeight);
	if (w > 0 && h > 0 && (viewer.width !== w || viewer.height !== h)) viewer.setSize(w, h);
	supersample(viewer);
}

export async function wake(host: HTMLElement, url: string, variant: Variant): Promise<boolean> {
	const l = takeLive(host);
	const token = ++l.token;
	l.usedAt = performance.now();
	l.leaving = false;
	if (l.fading) {
		clearTimeout(l.fading);
		l.fading = null;
	}
	if (l.host !== host) {
		await l.viewer.loadSkin(url, { model: model(variant) });
		if (token !== l.token) return false;
		l.host = host;
		fit(l.viewer, host);
		host.appendChild(l.viewer.canvas);
		l.viewer.renderPaused = false;
		l.life.chain(['wave', 'hop', 'turnAround']);
	} else if (l.life.idle()) {
		l.life.unpark();
		l.life.chain(['wave', 'hop', 'turnAround']);
	} else {
		l.life.resume();
	}
	l.viewer.renderPaused = false;
	requestAnimationFrame(() => {
		if (token === l.token) l.viewer.canvas.classList.add('skin-live--on');
	});
	return true;
}

export function lookAt(host: HTMLElement, e: PointerEvent) {
	const l = pool.find((x) => x.host === host);
	if (!l || l.leaving || l.fading) return;
	const r = host.getBoundingClientRect();
	l.life.look(((e.clientX - r.left) / r.width - 0.5) * 2, ((e.clientY - r.top) / r.height - 0.35) * 1.6);
}

export function sleep(host: HTMLElement, instant = false): Promise<void> {
	const l = pool.find((x) => x.host === host);
	if (!l) {
		for (const x of pool) if (!x.host) x.token++;
		return Promise.resolve();
	}
	const token = ++l.token;
	l.life.forget();
	l.life.wind();
	if (instant) {
		release(l);
		return Promise.resolve();
	}
	l.leaving = true;
	const since = performance.now();
	return new Promise((resolve) => {
		const wait = () => {
			if (token !== l.token) return resolve();
			if (!l.life.idle() && performance.now() - since < WIND_MAX_MS) {
				requestAnimationFrame(wait);
				return;
			}
			l.leaving = false;
			l.viewer.canvas.classList.remove('skin-live--on');
			l.fading = setTimeout(() => release(l), FADE_MS);
			resolve();
		};
		requestAnimationFrame(wait);
	});
}
