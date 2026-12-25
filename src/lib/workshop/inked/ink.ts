import { toLab, type Rgb } from '#lib/skins/draw/color.ts';

export const STYLES = ['bold', 'italic', 'underlined', 'strikethrough', 'obfuscated'] as const;
export type Style = (typeof STYLES)[number];

export type Inked = { text: string; stops: string[]; styles: Style[] };

export type Chunk = { text: string; color: string };

export const MOST_LETTERS = 80;
export const MOST_STOPS = 6;

const HEX = /^#[0-9a-f]{6}$/;
const splitter = new Intl.Segmenter(undefined, { granularity: 'grapheme' });

export const lettersOf = (text: string): string[] => Array.from(splitter.segment(text), (s) => s.segment);

export const cleanText = (raw: string): string => raw.replace(/\s/g, ' ').replace(/[\p{Cc}\u00a7\ufffe\uffff]|\p{Cs}/gu, '');

export const shortText = (raw: string): string => lettersOf(cleanText(raw)).slice(0, MOST_LETTERS).join('');

export const MOST_ROWS = 4;
export const MOST_ROWED = 180;

export const rowsOf = (text: string): string[] => text.split('\n');

export const flatText = (text: string): string =>
	text.includes('\n') ? rowsOf(text).map((row) => row.trim()).filter(Boolean).join(' ') : text;

export function tidyRows(rows: readonly string[]): string {
	let left = MOST_ROWED;
	const kept = rows.slice(0, MOST_ROWS).map((row) => {
		const letters = lettersOf(cleanText(row)).slice(0, left);
		left -= letters.length;
		return letters.join('');
	});
	return kept.join('\n').replace(/\n+$/, '');
}

export const readHex = (raw: unknown): string | null => {
	const hex = String(raw ?? '').trim().toLowerCase().replace(/^#?/, '#');
	return HEX.test(hex) ? hex : null;
};

export function readInked(raw: unknown): Inked | null {
	const x = raw as Partial<Inked> | null;
	if (!x || typeof x.text !== 'string' || !Array.isArray(x.stops)) return null;
	const stops = x.stops.flatMap((s) => readHex(s) ?? []).slice(0, MOST_STOPS);
	if (!stops.length) return null;
	const styles = Array.isArray(x.styles) ? STYLES.filter((s) => x.styles!.includes(s)) : [];
	return { text: tidyRows(rowsOf(x.text)), stops, styles };
}

export const sameInked = (a: Inked, b: Inked) => a.text === b.text && a.stops.join() === b.stops.join() && a.styles.join() === b.styles.join();

export const rgbOf = (hex: string): Rgb => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16)) as Rgb;

export const hexOf = (rgb: readonly number[]): string => '#' + rgb.map((v) => Math.round(v).toString(16).padStart(2, '0')).join('');

export function colorAt(stops: readonly string[], at: number): string {
	if (stops.length === 1) return stops[0];
	const place = Math.max(0, Math.min(1, at)) * (stops.length - 1);
	const from = Math.min(Math.floor(place), stops.length - 2);
	const a = rgbOf(stops[from]);
	const b = rgbOf(stops[from + 1]);
	return hexOf(a.map((v, i) => v + (b[i] - v) * (place - from)));
}

export const PALETTE = [
	{ code: '0', name: 'black', hex: '#000000' },
	{ code: '1', name: 'dark_blue', hex: '#0000aa' },
	{ code: '2', name: 'dark_green', hex: '#00aa00' },
	{ code: '3', name: 'dark_aqua', hex: '#00aaaa' },
	{ code: '4', name: 'dark_red', hex: '#aa0000' },
	{ code: '5', name: 'dark_purple', hex: '#aa00aa' },
	{ code: '6', name: 'gold', hex: '#ffaa00' },
	{ code: '7', name: 'gray', hex: '#aaaaaa' },
	{ code: '8', name: 'dark_gray', hex: '#555555' },
	{ code: '9', name: 'blue', hex: '#5555ff' },
	{ code: 'a', name: 'green', hex: '#55ff55' },
	{ code: 'b', name: 'aqua', hex: '#55ffff' },
	{ code: 'c', name: 'red', hex: '#ff5555' },
	{ code: 'd', name: 'light_purple', hex: '#ff55ff' },
	{ code: 'e', name: 'yellow', hex: '#ffff55' },
	{ code: 'f', name: 'white', hex: '#ffffff' }
] as const;

export type Named = (typeof PALETTE)[number];

const VIVID = 0.045;
const GREY = 0.01;
const DULL = 0.03;
const LOOKS = PALETTE.map((named) => ({ named, look: toLab(rgbOf(named.hex)) }));

export function nearest(hex: string): Named {
	const look = toLab(rgbOf(hex));
	const vivid = Math.hypot(look[1], look[2]) > VIVID;
	const far = (other: Rgb) => (look[0] - other[0]) ** 2 + 2 * ((look[1] - other[1]) ** 2 + (look[2] - other[2]) ** 2) + (vivid && Math.hypot(other[1], other[2]) < GREY ? DULL : 0);
	return LOOKS.reduce((best, next) => (far(next.look) < far(best.look) ? next : best)).named;
}

export type Dip = { step?: number; sixteen?: boolean };

export function dyed(units: readonly string[], stops: readonly string[], { step = 1, sixteen = false }: Dip = {}, from = 0, total = units.length): Chunk[] {
	const chunks: Chunk[] = [];
	const last = Math.max(1, total - 1);
	for (let at = 0; at < units.length; at += step) {
		const part = units.slice(at, at + step);
		const exact = colorAt(stops, (from + at + (part.length - 1) / 2) / last);
		const color = sixteen ? nearest(exact).hex : exact;
		const text = part.join('');
		const before = chunks.at(-1);
		if (before && (before.color === color || !text.trim())) before.text += text;
		else chunks.push({ text, color });
	}
	return chunks;
}
