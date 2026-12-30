import { FOV } from './fit.ts';

export type Point = readonly [number, number, number];
export type Framing = { zoom: number; lift: number; shift: number };

type Edges = { left: number; right: number; low: number; high: number };

const HALF = Math.tan(((FOV / 2) * Math.PI) / 180);
const STEPS = 36;
const TURN = Math.PI * 2;
const VIEW_FROM = 50;
const AIR = 1.06;
const FURTHEST = 0.22;
const CLOSEST = 1.15;
const SWING = 12;
const YIELD = 1.3;

const BODY_POINTS: Point[] = [-1, 1].flatMap((x) =>
	[-1, 1].flatMap((z): Point[] => [
		[x * 8, -16, z * 2.3],
		[x * 8, 8, z * 2.3],
		[x * 4.5, 16.5, z * 4.5]
	])
);

export class Silhouette {
	#views: Edges[] = Array.from({ length: STEPS }, () => ({ left: 0, right: 0, low: 0, high: 0 }));

	constructor() {
		this.add(BODY_POINTS);
	}

	add(points: Iterable<Point>) {
		for (const [x, y, z] of points) {
			this.#views.forEach((view, i) => {
				const angle = (i / STEPS) * TURN;
				const near = VIEW_FROM / Math.max(10, VIEW_FROM - (z * Math.cos(angle) - x * Math.sin(angle)));
				const side = (x * Math.cos(angle) + z * Math.sin(angle)) * near;
				view.left = Math.min(view.left, side);
				view.right = Math.max(view.right, side);
				view.low = Math.min(view.low, y * near);
				view.high = Math.max(view.high, y * near);
			});
		}
	}

	frame(spin: number, aspect: number): Framing {
		const { left, right, low, high } = this.#seen(spin);
		const wide = Math.max(0.2, aspect);
		const needed = Math.max((high - low) / 2, (right - left) / 2 / wide);
		const centred = Math.max(SWING, -left, right) / wide;
		const half = Math.max(needed, Math.min(centred, needed * YIELD)) * AIR;
		const reach = (half / AIR) * wide;
		const zoom = 16.5 / HALF / Math.max(1, half / HALF - 4.5);
		return { zoom: Math.max(FURTHEST, Math.min(CLOSEST, zoom)), lift: -(high + low) / 2, shift: Math.min(reach - right, Math.max(-reach - left, 0)) || 0 };
	}

	#seen(spin: number): Edges {
		const at = (((spin % TURN) + TURN) % TURN) * (STEPS / TURN);
		const from = this.#views[Math.floor(at) % STEPS];
		const to = this.#views[(Math.floor(at) + 1) % STEPS];
		const part = at - Math.floor(at);
		const between = (a: number, b: number) => a + (b - a) * part;
		return {
			left: between(from.left, to.left),
			right: between(from.right, to.right),
			low: between(from.low, to.low),
			high: between(from.high, to.high)
		};
	}
}
