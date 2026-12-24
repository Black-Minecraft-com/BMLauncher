import { alike, type Rgb } from './color.ts';
import { CELLS, SIDE, indexOf, regionAt, xOf, yOf, type Layout } from './layout.ts';

export type Pixels = Uint8ClampedArray<ArrayBuffer>;
export type Rgba = [number, number, number, number];

export const blankPixels = (): Pixels => new Uint8ClampedArray(CELLS * 4);

export function getPixel(pixels: Pixels, index: number): Rgba {
	const i = index * 4;
	return [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]];
}

export function rgbAt(pixels: Pixels, index: number): Rgb {
	const i = index * 4;
	return [pixels[i], pixels[i + 1], pixels[i + 2]];
}

export function setPixel(pixels: Pixels, index: number, [r, g, b, a]: Rgba): boolean {
	const i = index * 4;
	if (pixels[i] === r && pixels[i + 1] === g && pixels[i + 2] === b && pixels[i + 3] === a) return false;
	pixels[i] = r;
	pixels[i + 1] = g;
	pixels[i + 2] = b;
	pixels[i + 3] = a;
	return true;
}

export function samePixels(a: Pixels, b: Pixels): boolean {
	for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return false;
	return true;
}

export function line(from: number, to: number): number[] {
	let x = xOf(from);
	let y = yOf(from);
	const tx = xOf(to);
	const ty = yOf(to);
	const dx = Math.abs(tx - x);
	const dy = -Math.abs(ty - y);
	const sx = x < tx ? 1 : -1;
	const sy = y < ty ? 1 : -1;
	let slip = dx + dy;
	const out = [indexOf(x, y)];
	while (x !== tx || y !== ty) {
		const twice = slip * 2;
		if (twice >= dy) {
			slip += dy;
			x += sx;
		}
		if (twice <= dx) {
			slip += dx;
			y += sy;
		}
		out.push(indexOf(x, y));
	}
	return out;
}

export type Point = { x: number; y: number };

export function between(a: Point, b: Point, step: number, most = 400): Point[] {
	const count = Math.min(most, Math.max(1, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / step)));
	return Array.from({ length: count }, (_, i) => ({ x: a.x + ((b.x - a.x) * (i + 1)) / count, y: a.y + ((b.y - a.y) * (i + 1)) / count }));
}

export function stamp(layout: Layout, index: number, size: number): number[] {
	const region = regionAt(layout, index);
	if (!region) return [];
	const back = size > 2 ? 1 : 0;
	const out: number[] = [];
	for (let y = yOf(index) - back; y < yOf(index) - back + size; y++) {
		for (let x = xOf(index) - back; x < xOf(index) - back + size; x++) {
			if (x < region.u || y < region.v || x >= region.u + region.w || y >= region.v + region.h) continue;
			out.push(y * SIDE + x);
		}
	}
	return out;
}

export function flood(pixels: Pixels, layout: Layout, start: number): number[] {
	if (!regionAt(layout, start)) return [];
	const empty = pixels[start * 4 + 3] === 0;
	const color = rgbAt(pixels, start);
	const same = (i: number) => (pixels[i * 4 + 3] === 0 ? empty : !empty && alike(rgbAt(pixels, i), color));
	const seen = new Uint8Array(CELLS);
	const out = [start];
	seen[start] = 1;
	for (let head = 0; head < out.length; head++) {
		for (const next of layout.near[out[head]]) {
			if (seen[next]) continue;
			seen[next] = 1;
			if (same(next)) out.push(next);
		}
	}
	return out;
}

export function withMirror(layout: Layout, cells: readonly number[]): number[] {
	return [...new Set([...cells, ...cells.map((c) => layout.mirror[c]).filter((c) => c >= 0)])];
}
