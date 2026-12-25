import type { Variant } from '../../skins/api.ts';
import type { Painting } from './api.ts';

export type Look = 'doll' | 'flat' | 'game';
export type Suit = { url: string; variant: Variant };
export type Totem = { look: Look; suit: Suit | null };
export type Shot = { src: string; ratio: number; zoom: number; x: number; y: number; cells: number; frame: boolean };
export type Work = { totem: Totem; pictures: Record<string, Shot> };
export type Crop = { x: number; y: number; wide: number; high: number };

export const LOOKS: readonly Look[] = ['doll', 'flat', 'game'];
export const DETAILS = [16, 32, 128] as const;
export const MOST_ZOOM = 5;
const PLAIN_ID = /^[a-z0-9_.-]+$/;

export const firstWork = (): Work => ({ totem: { look: 'doll', suit: null }, pictures: {} });

export const newShot = (src: string, ratio: number): Shot => ({ src, ratio, zoom: 1, x: 0.5, y: 0.5, cells: 32, frame: true });

const within = (n: unknown, low: number, high: number, usual: number) => (typeof n === 'number' && Number.isFinite(n) ? Math.min(high, Math.max(low, n)) : usual);
const isPicture = (src: unknown): src is string => typeof src === 'string' && src.startsWith('data:image/');

function readShot(raw: Partial<Shot> | null): Shot | null {
	if (!isPicture(raw?.src)) return null;
	return {
		src: raw.src,
		ratio: within(raw.ratio, 0.01, 100, 1),
		zoom: within(raw.zoom, 1, MOST_ZOOM, 1),
		x: within(raw.x, 0, 1, 0.5),
		y: within(raw.y, 0, 1, 0.5),
		cells: DETAILS.find((d) => d === raw.cells) ?? 32,
		frame: raw.frame !== false
	};
}

export function readWork(raw: unknown): Work {
	const work = firstWork();
	const { totem, pictures } = (Array.isArray(raw) ? (raw[0] ?? {}) : {}) as { totem?: Partial<Totem>; pictures?: Record<string, Partial<Shot>> };
	const look = LOOKS.find((l) => l === totem?.look);
	if (look) work.totem.look = look;
	if (isPicture(totem?.suit?.url)) work.totem.suit = { url: totem.suit.url, variant: totem.suit.variant === 'slim' ? 'slim' : 'classic' };
	for (const [id, one] of Object.entries(pictures ?? {})) {
		const shot = readShot(one);
		if (shot && PLAIN_ID.test(id)) work.pictures[id] = shot;
	}
	return work;
}

export function cropOf(wide: number, high: number, aspect: number, { zoom, x, y }: Pick<Shot, 'zoom' | 'x' | 'y'>): Crop {
	const w = Math.min(wide, high * aspect) / zoom;
	const h = w / aspect;
	return { x: (wide - w) * x, y: (high - h) * y, wide: w, high: h };
}

export function shoved(shot: Shot, aspect: number, dx: number, dy: number): Shot {
	const crop = cropOf(shot.ratio, 1, aspect, shot);
	const slide = (at: number, room: number, by: number) => (room < 1e-6 ? at : Math.min(1, Math.max(0, at - by / room)));
	return { ...shot, x: slide(shot.x, shot.ratio - crop.wide, dx * crop.wide), y: slide(shot.y, 1 - crop.high, dy * crop.high) };
}

export function placesFor(ratios: readonly number[], paintings: readonly Painting[], taken: ReadonlySet<string>, first: string | null): string[] {
	const busy = new Set(taken);
	return ratios.flatMap((ratio, i) => {
		const off = (p: Painting) => Math.abs(Math.log(ratio / (p.wide / p.high)));
		const free = paintings.filter((p) => !busy.has(p.id)).sort((a, b) => off(a) - off(b) || b.wide * b.high - a.wide * a.high);
		const id = i === 0 && first ? first : free[0]?.id;
		if (!id) return [];
		busy.add(id);
		return [id];
	});
}

export function giveCommand(version: string, id: string): string | null {
	const [major, minor = 0, patch = 0] = version.split(/[-\s]/)[0].split('.').map(Number);
	const since = (a: number, b: number, c: number) => major > a || (major === a && (minor > b || (minor === b && patch >= c)));
	if (!since(1, 19, 4)) return null;
	if (since(1, 21, 5)) return `/give @s painting[painting/variant="${id}"]`;
	if (since(1, 20, 5)) return `/give @s painting[entity_data={id:"minecraft:painting",variant:"minecraft:${id}"}]`;
	return `/give @s painting{EntityTag:{variant:"minecraft:${id}"}}`;
}
