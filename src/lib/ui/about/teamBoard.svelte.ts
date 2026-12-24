import { Orbit } from './orbit.svelte.ts';
import { CORE_AT, FLOWS, TEAM } from './team.ts';

export class TeamBoard {
	width = $state(0);
	height = $state(0);

	readonly orbit = new Orbit(
		['core', ...TEAM.map((m) => m.id)],
		(id, w, h) => {
			const [x, y] = TEAM.find((m) => m.id === id)?.at ?? CORE_AT;
			return { x: w * x, y: h * y };
		},
		(id) => (TEAM.find((m) => m.id === id)?.role ? 100 : 72),
		FLOWS.map((f) => [f.from, f.to] as const)
	);

	readonly core = $derived(this.orbit.node('core'));

	readonly spots = $derived(
		TEAM.map((m) => {
			const n = this.orbit.node(m.id);
			return { m, x: n?.x ?? 0, y: n?.y ?? 0 };
		})
	);

	readonly flows = $derived(
		FLOWS.flatMap((f) => {
			const a = this.orbit.node(f.from);
			const b = this.orbit.node(f.to);
			if (!a || !b) return [];
			const len = Math.hypot(b.x - a.x, b.y - a.y) || 1;
			const ux = (b.x - a.x) / len;
			const uy = (b.y - a.y) / len;
			const ra = a.core ? 46 : 44;
			const rb = b.core ? 46 : 44;
			const x1 = a.x + ux * ra;
			const y1 = a.y + uy * ra;
			const x2 = b.x - ux * rb;
			const y2 = b.y - uy * rb;
			const run = Math.max(0, len - ra - rb);
			return [{ key: `${f.from}-${f.to}`, kind: f.kind, x1, y1, x2, y2, dx: x2 - x1, dy: y2 - y1, dur: Math.max(1.6, run / 130) }];
		})
	);

	fit() {
		this.orbit.resize(this.width, this.height);
	}

	stop() {
		this.orbit.stop();
	}
}

export type Flow = TeamBoard['flows'][number];
export type Spot = TeamBoard['spots'][number];
