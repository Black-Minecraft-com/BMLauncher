export type Screen = { x: number; y: number; width: number; height: number };

export type Marks = { folds: Record<string, string>[]; repeat: number; marks: string[] };

export type TickerJson = {
	max: number;
	tail: string;
	lit: string[];
	corner: string[];
	glow: string[];
	off: string;
	offCorner: string;
	edge: string;
	font: Record<string, string[]>;
};

const ROWS = 5;
const CELL = 2;
const NUMBER = /^[0-9]+$/;
const BLANK: boolean[] = Array(ROWS).fill(false);

function mark(text: string): string {
	let a = 0xdeadbeef;
	let b = 0x41c6ce57;
	for (let i = 0; i < text.length; i++) {
		const code = text.charCodeAt(i);
		a = Math.imul(a ^ code, 2654435761);
		b = Math.imul(b ^ code, 1597334677);
	}
	a = Math.imul(a ^ (a >>> 16), 2246822507) ^ Math.imul(b ^ (b >>> 13), 3266489909);
	b = Math.imul(b ^ (b >>> 16), 2246822507) ^ Math.imul(a ^ (a >>> 13), 3266489909);
	return [b, a].map((part) => (part >>> 0).toString(16).padStart(8, '0')).join('');
}

export function censor({ folds, repeat, marks }: Marks): (text: string) => boolean {
	const known = new Set(marks);
	if (!folds.length || !known.size) throw new Error('empty filter');
	const runsOf = (text: string, letters: Record<string, string>) => [...text].map((c) => letters[c] ?? c).join('').match(/(.)\1*/g) ?? [];
	const reads = (runs: string[], from: number, prefix: string, whole: boolean): boolean => {
		if (from === runs.length) return whole && known.has(mark(prefix));
		for (let n = 1; n <= Math.min(runs[from].length, repeat); n++) {
			const next = prefix + runs[from].slice(0, n);
			if ((!whole && known.has(mark(next))) || reads(runs, from + 1, next, whole)) return true;
		}
		return false;
	};
	const isWord = (token: string) => !NUMBER.test(token) && folds.some((letters, i) => reads(runsOf(token, letters), 0, `w${i}:`, true));
	const hides = (text: string) =>
		folds.some((letters, i) => {
			const runs = runsOf(text, letters);
			return runs.some((_, from) => reads(runs, from, `a${i}:`, false));
		});
	const exact = (text: string) => [...text].some((_, from) => [...text.slice(from)].some((_, more) => known.has(mark(`e:${text.slice(from, from + more + 1)}`))));
	return (text) => {
		const joined = text.replaceAll('_', '');
		if (exact(joined)) return false;
		if (NUMBER.test(joined)) return true;
		if (hides(joined)) return false;
		const tokens = text.split('_');
		return !tokens.some((_, from) =>
			tokens.slice(from).some((_, more) => {
				const run = tokens.slice(from, from + more + 1).join('');
				return isWord(run) || isWord(run.replace(/^[0-9]+|[0-9]+$/g, ''));
			})
		);
	};
}

export class Ticker {
	readonly max: number;
	private readonly clean: (text: string) => boolean;

	constructor(
		private readonly json: TickerJson,
		marks: Marks
	) {
		this.max = json.max;
		this.clean = censor(marks);
	}

	tidy(typed: string): string {
		return typed
			.toLowerCase()
			.replace(/[^a-z0-9а-яё]+/g, '_')
			.replace(/^_/, '')
			.slice(0, this.max);
	}

	allows(text: string | undefined): text is string {
		return !!text && text.length <= this.max && /^[a-z0-9а-яё]+(_[a-z0-9а-яё]+)*$/.test(text) && this.clean(text);
	}

	private columns(text: string): boolean[][] {
		const columns: boolean[][] = [];
		for (const letter of text + this.json.tail) {
			const rows = this.json.font[letter];
			for (let i = 0; i < rows[0].length; i++) columns.push(rows.map((row) => row[i] === '1'));
			if (letter !== '_') columns.push(BLANK);
		}
		if (columns.length % CELL) columns.push(BLANK);
		return columns;
	}

	frames(text: string): number {
		return this.columns(text).length / CELL;
	}

	draw(image: CanvasImageSource & { width: number; height: number }, screen: Screen, sourceFrames: number, text: string, shine: boolean): HTMLCanvasElement {
		const columns = this.columns(text);
		const frames = columns.length / CELL;
		const tall = image.height / sourceFrames;
		const canvas = document.createElement('canvas');
		canvas.width = image.width;
		canvas.height = tall * frames;
		const ctx = canvas.getContext('2d', { willReadFrequently: true });
		if (!ctx) throw new Error('canvas');
		for (let frame = 0; frame < frames; frame++) {
			const top = frame * tall;
			ctx.drawImage(image, 0, 0, image.width, tall, 0, top, image.width, tall);
			ctx.clearRect(screen.x, top + screen.y, screen.width, screen.height);
			for (let j = 0; j < screen.height; j++) {
				for (let i = 0; i < screen.width; i++) {
					const color = this.pixel(columns, frame, i, j, shine);
					if (!color) continue;
					ctx.fillStyle = color;
					ctx.fillRect(screen.x + i, top + screen.y + j, 1, 1);
				}
			}
		}
		return canvas;
	}

	private pixel(columns: boolean[][], frame: number, i: number, j: number, shine: boolean): string | null {
		const { lit, corner, glow, off, offCorner, edge } = this.json;
		const row = Math.floor((j - 1) / CELL);
		if (j < 1 || row >= ROWS) return shine ? null : edge;
		const led = Math.floor(i / CELL);
		const bright = i % CELL === 0 && (j - 1) % CELL === 0;
		if (columns[(led + frame * CELL) % columns.length][row]) {
			const colors = shine ? glow : bright ? corner : lit;
			return colors[led % colors.length];
		}
		return shine ? null : bright ? offCorner : off;
	}
}
