export const WIDE = 10;
export const HIGH = 16;
export const CELLS = WIDE * HIGH;
export const SHEET_WIDE = 64;
export const SHEET_HIGH = 32;

const COLOR = /^#[0-9a-f]{6}$/;
const LINING = 0.6;
const WING_LEFT = 22;
const WING = [
	'######....',
	'#######...',
	'########..',
	'########..',
	'########..',
	'#########.',
	'#########.',
	'#########.',
	'#########.',
	'##########',
	'##########',
	'##########',
	'##########',
	'##########',
	'.#########',
	'.#########',
	'.#########',
	'..########',
	'..########',
	'...#######'
];
const WING_DEEP = 2;

export type Cape = readonly string[];

export const plainCape = (color: string): Cape => Array.from({ length: CELLS }, () => color);

export function readCape(raw: unknown): Cape | null {
	return Array.isArray(raw) && raw.length === CELLS && raw.every((c) => typeof c === 'string' && COLOR.test(c)) ? raw : null;
}

export const sameCape = (a: Cape, b: Cape) => a.every((c, i) => c === b[i]);

export const mirrored = (cell: number) => cell - (cell % WIDE) + WIDE - 1 - (cell % WIDE);

export function between(from: number, to: number): number[] {
	const x = from % WIDE;
	const y = Math.floor(from / WIDE);
	const dx = (to % WIDE) - x;
	const dy = Math.floor(to / WIDE) - y;
	const steps = Math.max(Math.abs(dx), Math.abs(dy), 1);
	return Array.from({ length: steps + 1 }, (_, i) => Math.round(y + (dy * i) / steps) * WIDE + Math.round(x + (dx * i) / steps));
}

export function painted(cape: Cape, cells: readonly number[], color: string): Cape {
	const next = [...cape];
	for (const cell of cells) next[cell] = color;
	return next;
}

export function spot(cape: Cape, cell: number): number[] {
	const from = cape[cell];
	const seen = new Set([cell]);
	for (const at of seen) {
		const x = at % WIDE;
		const near = [x > 0 ? at - 1 : -1, x < WIDE - 1 ? at + 1 : -1, at - WIDE, at + WIDE];
		for (const n of near) if (n >= 0 && n < CELLS && cape[n] === from) seen.add(n);
	}
	return [...seen];
}

export function colorsOf(cape: Cape, most = 10): string[] {
	const counts = new Map<string, number>();
	for (const c of cape) counts.set(c, (counts.get(c) ?? 0) + 1);
	return [...counts].sort((a, b) => b[1] - a[1]).slice(0, most).map(([c]) => c);
}

export const rgbOf = (color: string): [number, number, number] => [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16)) as [number, number, number];

export const hexOf = (rgb: readonly number[]) => `#${rgb.map((v) => v.toString(16).padStart(2, '0')).join('')}`;

export const pack = (cape: Cape) => cape.map((c) => c.slice(1)).join('');

export function unpack(raw: unknown): Cape | null {
	return typeof raw === 'string' ? readCape(raw.match(/.{6}/g)?.map((c) => `#${c}`)) : null;
}

export function sheet(cape: Cape): Uint8ClampedArray<ArrayBuffer> {
	const out = new Uint8ClampedArray(SHEET_WIDE * SHEET_HIGH * 4);
	const put = (x: number, y: number, color: string, light = 1) => out.set([...rgbOf(color).map((v) => Math.round(v * light)), 255], (y * SHEET_WIDE + x) * 4);
	for (let x = 0; x < WIDE; x++) {
		put(1 + x, 0, cape[x]);
		put(1 + WIDE + x, 0, cape[CELLS - WIDE + x]);
	}
	for (let y = 0; y < HIGH; y++) {
		const row = y * WIDE;
		put(0, 1 + y, cape[row]);
		put(1 + WIDE, 1 + y, cape[row + WIDE - 1]);
		for (let x = 0; x < WIDE; x++) {
			put(1 + x, 1 + y, cape[row + x]);
			put(2 + WIDE + x, 1 + y, cape[row + WIDE - 1 - x], LINING);
		}
	}
	const feather = (x: number, y: number, col: number, row: number) => {
		if (WING[row][col] === '#') put(WING_LEFT + x, y, cape[Math.floor((row * HIGH) / WING.length) * WIDE + WIDE - 1 - col]);
	};
	for (let row = 0; row < WING.length; row++) {
		const y = WING_DEEP + row;
		feather(0, y, WIDE - 1, row);
		feather(WING_DEEP * 2 + WIDE - 1, y, 0, row);
		for (let col = 0; col < WIDE; col++) feather(WING_DEEP * 2 + WIDE + col, y, col, row);
	}
	for (let col = 0; col < WIDE; col++) {
		feather(WING_DEEP + WIDE - 1 - col, 0, col, 0);
		feather(WING_DEEP + WIDE * 2 - 1 - col, 0, col, WING.length - 1);
	}
	return out;
}
