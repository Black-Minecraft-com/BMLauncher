import type { Layout } from './layout.ts';
import type { Pixels } from './paint.ts';

export type Rgb = [number, number, number];
export type Hsv = { h: number; s: number; v: number };
type Lab = [number, number, number];
type Lch = { l: number; c: number; h: number };

const GREY = 0.04;
const FAINT = 0.015;
const HUE_REACH = 0.55;
const GREY_REACH = 0.22;
const JITTER = 0.075;
const ALIKE = 0.055;
const ALIKE_RGB = 22;

export function hsvToRgb({ h, s, v }: Hsv): Rgb {
	const f = (n: number) => {
		const k = (n + h / 60) % 6;
		return Math.round(255 * (v - v * s * Math.max(0, Math.min(k, 4 - k, 1))));
	};
	return [f(5), f(3), f(1)];
}

export function rgbToHsv([r, g, b]: Rgb): Hsv {
	const max = Math.max(r, g, b);
	const d = max - Math.min(r, g, b);
	let h = 0;
	if (d) h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
	return { h: h * 60, s: max ? d / max : 0, v: max / 255 };
}

export const css = ([r, g, b]: Rgb) => `rgb(${r} ${g} ${b})`;

const linear = (x: number) => (x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4);
const gamma = (x: number) => (x <= 0.0031308 ? x * 12.92 : 1.055 * x ** (1 / 2.4) - 0.055);
const LINEAR = Float64Array.from({ length: 256 }, (_, i) => linear(i / 255));

export function toLab(color: Rgb): Lab {
	const r = LINEAR[color[0]];
	const g = LINEAR[color[1]];
	const b = LINEAR[color[2]];
	const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
	const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
	const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
	return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
}

export function fromLab([L, a, b]: Lab): Rgb {
	const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
	const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
	const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
	const out = (x: number) => Math.round(255 * Math.min(1, Math.max(0, gamma(Math.max(0, x)))));
	return [
		out(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
		out(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
		out(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s)
	];
}

export function gap(a: Rgb, b: Rgb): number {
	if (a[0] === b[0] && a[1] === b[1] && a[2] === b[2]) return 0;
	const p = toLab(a);
	const q = toLab(b);
	return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]);
}

export function alike(a: Rgb, b: Rgb): boolean {
	return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]) < ALIKE_RGB || gap(a, b) < ALIKE;
}

function toLch(color: Rgb): Lch {
	const [l, a, b] = toLab(color);
	return { l, c: Math.hypot(a, b), h: Math.atan2(b, a) };
}

const fromLch = ({ l, c, h }: Lch): Rgb => fromLab([l, c * Math.cos(h), c * Math.sin(h)]);
const turn = (a: number, b: number) => Math.atan2(Math.sin(a - b), Math.cos(a - b));

export function enliven(color: Rgb, random: () => number): Rgb {
	const [l, a, b] = toLab(color);
	const shift = (random() - 0.5) * JITTER;
	const room = l + shift > 0.99 || l + shift < 0.03 ? -shift : shift;
	return fromLab([l + room, a, b]);
}

function related(p: Lch, from: Lch): boolean {
	if (from.c <= GREY) return p.c <= GREY + 0.01 && Math.abs(p.l - from.l) < GREY_REACH;
	return p.c > FAINT && Math.abs(turn(p.h, from.h)) < HUE_REACH;
}

export function repainter(fromRgb: Rgb, toRgb: Rgb): (color: Rgb) => Rgb | null {
	const from = toLch(fromRgb);
	const to = toLch(toRgb);
	const up = Math.min(1, Math.max(0, 0.98 - to.l) / 0.25);
	const down = Math.min(1, Math.max(0, to.l - 0.03) / 0.25);
	return (color) => {
		const p = toLch(color);
		if (!related(p, from)) return null;
		const d = p.l - from.l;
		const l = to.l + d * (d > 0 ? up : down);
		if (from.c <= GREY) return fromLch({ l, c: to.c, h: to.h });
		return fromLch({ l, c: to.c * Math.min(1.6, Math.max(0.3, p.c / from.c)), h: to.h + turn(p.h, from.h) * 0.5 });
	};
}

export function palette(pixels: Pixels, layout: Layout, most: number): Rgb[] {
	const counts = new Map<number, number>();
	for (let i = 0; i < layout.regionOf.length; i++) {
		if (layout.regionOf[i] < 0 || pixels[i * 4 + 3] < 128) continue;
		const key = (pixels[i * 4] << 16) | (pixels[i * 4 + 1] << 8) | pixels[i * 4 + 2];
		counts.set(key, (counts.get(key) ?? 0) + 1);
	}
	const out: Rgb[] = [];
	for (const [key] of [...counts].sort((a, b) => b[1] - a[1])) {
		const color: Rgb = [key >> 16, (key >> 8) & 255, key & 255];
		if (out.some((c) => alike(c, color))) continue;
		out.push(color);
		if (out.length === most) break;
	}
	return out;
}
