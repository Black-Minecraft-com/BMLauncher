export type Bounds = { reach: number; low: number; high: number };

export const BODY: Bounds = { reach: 8, low: -16, high: 16 };

export const FOV = 38;

const HALF = Math.tan(((FOV / 2) * Math.PI) / 180);
const MARGIN_UP = 1.25;
const MARGIN_SIDE = 1.1;
const DEPTH = 0.5;

export function join(a: Bounds | null, b: Bounds | null): Bounds | null {
	if (!a) return b;
	if (!b) return a;
	return { reach: Math.max(a.reach, b.reach), low: Math.min(a.low, b.low), high: Math.max(a.high, b.high) };
}

export function grew(before: Bounds, after: Bounds): boolean {
	return after.reach - before.reach > 0.4 || before.low - after.low > 0.4 || after.high - before.high > 0.4;
}

export function distanceFor(zoom: number): number {
	return 4.5 + 16.5 / HALF / zoom;
}

export function fit(bounds: Bounds, aspect: number): { zoom: number; lift: number } {
	const half = Math.max(((bounds.high - bounds.low) / 2) * MARGIN_UP, (bounds.reach * MARGIN_SIDE) / Math.max(0.2, aspect));
	const distance = half / HALF + bounds.reach * DEPTH;
	const zoom = 16.5 / HALF / (distance - 4.5);
	return { zoom: Math.max(0.22, Math.min(1.1, zoom)), lift: -(bounds.high + bounds.low) / 2 };
}

export function inFrame(bounds: Bounds, zoom: number, aspect: number, shift: number): boolean {
	const height = HALF * (distanceFor(zoom) - bounds.reach * DEPTH) * 0.94;
	return bounds.high + shift <= height && bounds.low + shift >= -height && bounds.reach <= height * aspect;
}

export function squeeze(bounds: Bounds, zoom: number, aspect: number, shift: number): number {
	let z = zoom;
	while (z > 0.22 && !inFrame(bounds, z, aspect, shift)) z *= 0.94;
	return z;
}
