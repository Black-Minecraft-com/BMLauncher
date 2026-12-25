import type { Rare, Sheet } from './api.ts';
import { rgbOf, type Chunk, type Style } from './ink.ts';

export type Run = [x: number, y: number, wide: number];
export type Glyph = { runs: Run[]; dot: number; top: number; step: number; bold: number };
export type Pixels = { width: number; height: number; data: ArrayLike<number> };

export const LINE = 9;
const BASELINE = 7;
const SPACE: Glyph = { runs: [], dot: 1, top: 0, step: 4, bold: 1 };
const LOST: Glyph = { runs: [[0, 0, 5], [0, 7, 5], ...Array.from({ length: 6 }, (_, y): Run[] => [[0, y + 1, 1], [4, y + 1, 1]]).flat()], dot: 1, top: 0, step: 6, bold: 1 };

function runsOf(wide: number, high: number, lit: (x: number, y: number) => boolean): Run[] {
	const runs: Run[] = [];
	for (let y = 0; y < high; y++) {
		for (let x = 0; x < wide; x++) {
			if (!lit(x, y)) continue;
			let end = x + 1;
			while (end < wide && lit(end, y)) end++;
			runs.push([x, y, end - x]);
			x = end;
		}
	}
	return runs;
}

const reach = (runs: readonly Run[]) => runs.reduce((most, [x, , wide]) => Math.max(most, x + wide), 0);

export function cutSheet({ rows, height, ascent }: Omit<Sheet, 'art'>, art: Pixels): [string, Glyph][] {
	const cells = rows.map((row) => [...row]);
	const wide = Math.floor(art.width / Math.max(...cells.map((r) => r.length)));
	const high = Math.floor(art.height / rows.length);
	const dot = height / high;
	return cells.flatMap((row, line) =>
		row.flatMap((sign, column): [string, Glyph][] => {
			if (sign === '\0' || sign === ' ') return [];
			const runs = runsOf(wide, high, (x, y) => art.data[((line * high + y) * art.width + column * wide + x) * 4 + 3] > 0);
			return [[sign, { runs, dot, top: BASELINE - ascent, step: Math.floor(0.5 + reach(runs) * dot) + 1, bold: 1 }]];
		})
	);
}

function halved(wide: number, lit: (x: number, y: number) => boolean): Glyph {
	return { runs: runsOf(wide, 16, lit), dot: 0.5, top: 0, step: Math.floor(wide / 2) + 1, bold: 0.5 };
}

export function cutHex(bits: string, span: [number, number] | null): Glyph {
	const row = bits.length / 16;
	const lines = Array.from({ length: 16 }, (_, y) => [...bits.slice(y * row, (y + 1) * row)].map((c) => parseInt(c, 16).toString(2).padStart(4, '0')).join(''));
	const lefts = lines.map((l) => l.indexOf('1')).filter((x) => x >= 0);
	const [left, right] = span ?? (lefts.length ? [Math.min(...lefts), Math.max(...lines.map((l) => l.lastIndexOf('1')))] : [0, row * 4 - 1]);
	return halved(right - left + 1, (x, y) => lines[y][left + x] === '1');
}

export function cutPage(letter: string, size: number, page: Pixels): Glyph {
	const code = letter.codePointAt(0)! & 255;
	const left = size >> 4;
	const wide = (size & 15) + 1 - left;
	return halved(wide, (x, y) => page.data[(((code >> 4) * 16 + y) * page.width + (code & 15) * 16 + left + x) * 4 + 3] > 0);
}

export class Face {
	#glyphs = new Map<string, Glyph>();
	#twins = new Map<number, Glyph[]>();
	#asked = new Set<string>();

	add(found: Iterable<[string, Glyph]>) {
		for (const [sign, glyph] of found) if (!this.#glyphs.has(sign)) this.#glyphs.set(sign, glyph);
		this.#twins.clear();
	}

	missing(text: string): string {
		const lost = [...new Set(text)].filter((c) => c !== ' ' && !/\p{M}|\u200d/u.test(c) && !this.#glyphs.has(c) && !this.#asked.has(c));
		return lost.join('');
	}

	asked(letters: string) {
		for (const c of letters) this.#asked.add(c);
	}

	glyphs(text: string): Glyph[] {
		return [...text].flatMap((c) => (c === ' ' ? SPACE : /[\ufe00-\ufe0f\u200d]/.test(c) ? [] : (this.#glyphs.get(c) ?? LOST)));
	}

	wide(text: string, bold = false): number {
		return this.glyphs(text).reduce((sum, g) => sum + g.step + (bold ? g.bold : 0), 0);
	}

	twin(glyph: Glyph): Glyph {
		if (!glyph.runs.length) return glyph;
		if (!this.#twins.size) {
			for (const g of this.#glyphs.values()) if (g.runs.length && g.dot === 1) this.#twins.set(g.step, [...(this.#twins.get(g.step) ?? []), g]);
		}
		const same = this.#twins.get(Math.ceil(glyph.step));
		return same ? same[Math.floor(Math.random() * same.length)] : glyph;
	}
}

export function wrapped(units: readonly string[], most: number, wide: (text: string) => number): string[][] {
	const lines: string[][] = [[]];
	const words: string[][] = [];
	for (const unit of units) {
		if (!words.length || (unit === ' ') !== (words.at(-1)![0] === ' ')) words.push([]);
		words.at(-1)!.push(unit);
	}
	let used = 0;
	for (const word of words) {
		const size = wide(word.join(''));
		if (used + size <= most) {
			lines.at(-1)!.push(...word);
			used += size;
			continue;
		}
		if (word[0] === ' ') {
			lines.push([]);
			used = 0;
			continue;
		}
		if (used) lines.push([]);
		used = 0;
		for (const unit of word) {
			const step = wide(unit);
			if (used + step > most && used) {
				lines.push([]);
				used = 0;
			}
			lines.at(-1)!.push(unit);
			used += step;
		}
	}
	return lines.length > 1 ? lines.filter((l) => l.some((u) => u !== ' ')) : lines;
}

type Pen = { fillStyle: unknown; fillRect: (x: number, y: number, w: number, h: number) => void };

export function drawLine(pen: Pen, face: Face, chunks: readonly Chunk[], styles: readonly Style[], at: { x: number; y: number; scale: number; shadow: boolean }) {
	const has = (s: Style) => styles.includes(s);
	const [bold, italic, under, strike, magic] = [has('bold'), has('italic'), has('underlined'), has('strikethrough'), has('obfuscated')];
	const pass = (shift: boolean) => {
		let x = at.x;
		const rect = (left: number, top: number, wide: number, high: number) => pen.fillRect(Math.round(left * at.scale), Math.round(top * at.scale), Math.max(1, Math.round((left + wide) * at.scale) - Math.round(left * at.scale)), Math.max(1, Math.round((top + high) * at.scale) - Math.round(top * at.scale)));
		for (const { text, color } of chunks) {
			pen.fillStyle = shift ? `rgb(${rgbOf(color).map((v) => v >> 2).join(' ')})` : color;
			const start = x;
			for (const own of face.glyphs(text)) {
				const g = magic ? face.twin(own) : own;
				const off = shift ? own.bold : 0;
				for (const [gx, gy, wide] of g.runs) {
					const top = g.top + gy * g.dot;
					const lean = italic ? 1 - 0.25 * top : 0;
					rect(x + gx * g.dot + lean + off, at.y + top + off, wide * g.dot + (bold ? own.bold : 0), g.dot);
				}
				x += own.step + (bold ? own.bold : 0);
			}
			const off = shift ? 1 : 0;
			if (under) rect(start - 1 + off, at.y + 8 + off, x - start + 1, 1);
			if (strike) rect(start - 1 + off, at.y + 3.5 + off, x - start + 1, 1);
		}
	};
	if (at.shadow) pass(true);
	pass(false);
}
