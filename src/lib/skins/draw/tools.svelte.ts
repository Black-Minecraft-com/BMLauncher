import type { Hsv } from './color.ts';

export type Tool = 'brush' | 'eraser' | 'fill' | 'pipette' | 'recolor' | 'turn';

const KEY = 'skin-draw-tools';
export const SIZES = [1, 2, 3] as const;

type Saved = { size: number; mirror: boolean; lively: boolean; grid: boolean; color: Hsv };

const FIRST: Saved = { size: 1, mirror: true, lively: false, grid: true, color: { h: 336, s: 0.46, v: 0.93 } };

const within = (x: unknown, most: number, fallback: number) => (typeof x === 'number' && x >= 0 && x <= most ? x : fallback);

function read(): Saved {
	try {
		const s = JSON.parse(localStorage.getItem(KEY) ?? 'null') as Partial<Saved> | null;
		if (!s) return FIRST;
		const { h, s: sat, v } = s.color ?? FIRST.color;
		return {
			size: SIZES.find((n) => n === s.size) ?? 1,
			mirror: s.mirror ?? FIRST.mirror,
			lively: s.lively ?? FIRST.lively,
			grid: s.grid ?? FIRST.grid,
			color: { h: within(h, 360, FIRST.color.h), s: within(sat, 1, FIRST.color.s), v: within(v, 1, FIRST.color.v) }
		};
	} catch {
		return FIRST;
	}
}

export class DrawTools {
	#saved = read();
	tool = $state<Tool>('brush');
	size = $state(this.#saved.size);
	mirror = $state(this.#saved.mirror);
	lively = $state(this.#saved.lively);
	grid = $state(this.#saved.grid);
	through = $state(false);
	color = $state.raw<Hsv>(this.#saved.color);

	keep() {
		const { size, mirror, lively, grid, color } = this;
		try {
			localStorage.setItem(KEY, JSON.stringify({ size, mirror, lively, grid, color }));
		} catch {
			return;
		}
	}
}
