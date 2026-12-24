import type { Cosmetic } from './catalog';
import type { Ticker } from './ticker';

export type Dye = { id: string; name: Record<string, string>; fire: string; colors: string[] };

export type Effect = { id: string; name: Record<string, string>; particle: string; motion: 'scatter' | 'swirl'; rate: number; color: string };

const SEPARATOR = '__';
const PLAIN = 'plain';
const STRETCH = 0.6;
const GLOW_FLOOR = 0.35;

const clamp = (v: number) => Math.max(0, Math.min(1, v));

export const baseOf = (id: string): string => id.split(SEPARATOR)[0];
export const dyeOf = (id: string): string | undefined => id.split(SEPARATOR)[1];
export const effectOf = (id: string): string | undefined => id.split(SEPARATOR)[2];
export const textOf = (id: string): string | undefined => id.split(SEPARATOR)[3];

export function styled(item: Cosmetic, dye: Dye | undefined, effect: Effect | undefined): Cosmetic {
	if (!item.model) return item;
	const burning = item.aura?.particle.endsWith('flame');
	const aura = dye && item.aura && burning ? { ...item.aura, particle: `minecraft:${dye.fire}` } : item.aura;
	const parts = item.inscription
		? [baseOf(item.id), dye?.id ?? PLAIN, effect?.id ?? PLAIN, item.inscription.text]
		: effect ? [baseOf(item.id), dye?.id ?? PLAIN, effect.id] : dye ? [baseOf(item.id), dye.id] : [baseOf(item.id)];
	return { ...item, id: parts.join(SEPARATOR), dye, effect, aura: effect ? undefined : aura };
}

export function written(item: Cosmetic, ticker: Ticker, text: string | undefined): Cosmetic {
	if (!item.ticker || !ticker.allows(text)) return item;
	const frames = ticker.frames(text);
	return styled({ ...item, frames, inscription: { text, ticker, frames: item.frames ?? 1 } }, item.dye, item.effect);
}

const hex = (color: [number, number, number]) => `#${color.map((v) => v.toString(16).padStart(2, '0')).join('')}`;

export function sparkles(item: Cosmetic): string[] {
	const { dye } = item;
	return dye ? [0.5, 0.75, 1].map((tone) => hex(ramp(dye.colors, tone))) : (item.tint ?? ['#ffe9a0']);
}

function ramp(colors: string[], tone: number): [number, number, number] {
	const at = clamp(tone) * (colors.length - 1);
	const low = Math.min(Math.floor(at), colors.length - 2);
	const channel = (color: string, i: number) => parseInt(color.slice(1 + i * 2, 3 + i * 2), 16);
	const mixed = (i: number) => {
		const a = channel(colors[low], i);
		return Math.round(a + (channel(colors[low + 1], i) - a) * (at - low));
	};
	return [mixed(0), mixed(1), mixed(2)];
}

const toneOf = (r: number, g: number, b: number) => Math.floor((Math.max(r, g, b) * 10 + r * 3 + g * 6 + b) / 20);

function percentile(histogram: number[], wanted: number): number {
	let seen = 0;
	for (let i = 0; i < histogram.length; i++) {
		seen += histogram[i];
		if (seen > wanted) return i;
	}
	return histogram.length - 1;
}

function surface(dye: Dye, histogram: number[]) {
	const total = histogram.reduce((sum, count) => sum + count, 0);
	const low = percentile(histogram, total * 0.02);
	const high = Math.max(low + 1, percentile(histogram, total * 0.98));
	return histogram.map((_, i) => {
		const plain = i / 255;
		return ramp(dye.colors, plain + (clamp((i - low) / (high - low)) - plain) * STRETCH);
	});
}

function glowing(dye: Dye) {
	return Array.from({ length: 256 }, (_, i) => {
		const tone = i / 255;
		return ramp(dye.colors, GLOW_FLOOR + (1 - GLOW_FLOOR) * tone).map((v) => Math.round(v * tone));
	});
}

export function repaint(pixels: Uint8ClampedArray, dye: Dye, glow: boolean) {
	const histogram = new Array<number>(256).fill(0);
	for (let i = 0; i < pixels.length; i += 4) {
		if (pixels[i + 3]) histogram[toneOf(pixels[i], pixels[i + 1], pixels[i + 2])]++;
	}
	const table = glow ? glowing(dye) : surface(dye, histogram);
	for (let i = 0; i < pixels.length; i += 4) {
		if (!pixels[i + 3]) continue;
		const color = table[toneOf(pixels[i], pixels[i + 1], pixels[i + 2])];
		pixels[i] = color[0];
		pixels[i + 1] = color[1];
		pixels[i + 2] = color[2];
	}
}
