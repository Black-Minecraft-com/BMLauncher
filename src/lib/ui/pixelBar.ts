export type BarState = 'run' | 'paused' | 'failed' | 'done';
export type BarLayout = { count: number; cube: number; gap: number };

export const RUNNERS = 4;
const GAP = 2;

export function snapped(px: number, dpr: number): number {
	const ratio = dpr > 0 ? dpr : 1;
	return Math.max(1, Math.round(px * ratio)) / ratio;
}

export function barLayout(width: number, size: number, dpr: number): BarLayout {
	const gap = snapped(GAP, dpr);
	const fits = [size, size + 1, size - 1].map((px) => {
		const cube = snapped(px, dpr);
		const count = Math.max(0, Math.floor((width + gap + 0.01) / (cube + gap)));
		return { count, cube, gap, spare: width - count * (cube + gap) };
	});
	const { count, cube } = fits.reduce((best, f) => (f.spare < best.spare ? f : best));
	return { count, cube, gap };
}

export function litCubes(part: number | null, count: number, state: BarState): number {
	if (state === 'done') return count;
	if (part === null) return 0;
	const lit = Math.floor(Math.min(1, Math.max(0, part)) * count + 1e-6);
	return part < 1 ? Math.min(lit, Math.max(0, count - 1)) : lit;
}

export function partOf(percent: number | null | undefined): number | null {
	return percent === null || percent === undefined ? null : percent / 100;
}
