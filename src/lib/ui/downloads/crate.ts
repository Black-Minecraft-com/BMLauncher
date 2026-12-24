export const COLS = 8;
export const ROWS = 6;
export const CELLS = COLS * ROWS;

export type Mood = 'sleep' | 'work' | 'wait' | 'done' | 'failed';
export type Mark = 'done' | 'failed' | null;
export type Cube = { x: number; y: number; shade: number };

export function crateMood(running: number, queued: number, mark: Mark): Mood {
	if (running > 0) return 'work';
	if (queued > 0) return 'wait';
	return mark ?? 'sleep';
}

export function together(parts: readonly (number | null)[]): number | null {
	const known = parts.filter((p) => p !== null);
	return known.length ? known.reduce((a, b) => a + b, 0) / known.length : null;
}

const ALL: readonly Cube[] = Array.from({ length: CELLS }, (_, i) => {
	const row = Math.floor(i / COLS);
	const x = ((i % COLS) * 3 + row * 5) % COLS;
	const y = ROWS - 1 - row;
	return { x, y, shade: (x * 7 + y * 13 + ((x * y) % 5)) % 3 };
});

export function cubes(part: number): readonly Cube[] {
	return ALL.slice(0, Math.round(Math.min(1, Math.max(0, part)) * CELLS));
}
