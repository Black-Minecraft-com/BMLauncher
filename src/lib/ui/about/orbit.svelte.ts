export type OrbitNode = {
	id: string;
	x: number;
	y: number;
	vx: number;
	vy: number;
	hx: number;
	hy: number;
	rx: number;
	up: number;
	down: number;
	core: boolean;
};

const SPRING = 0.045;
const HOME = 0.006;
const DAMPING = 0.8;
const PUSH = 0.35;
const MARGIN = 14;
const REST = 0.02;
const DRAG_START = 4;

type Drag = { node: OrbitNode; dx: number; dy: number; sx: number; sy: number; moved: boolean; px: number; py: number };

export class Orbit {
	nodes = $state<OrbitNode[]>([]);
	dragging = $state<string | null>(null);
	width = 0;
	height = 0;
	private drag: Drag | null = null;
	private frame = 0;
	private touched = false;
	private suppress = false;

	constructor(
		private ids: readonly string[],
		private home: (id: string, w: number, h: number) => { x: number; y: number },
		private tall: (id: string) => number,
		private links: readonly (readonly [string, string])[]
	) {}

	resize(w: number, h: number) {
		if (!w || !h || (w === this.width && h === this.height)) return;
		const sx = this.width ? w / this.width : 1;
		const sy = this.height ? h / this.height : 1;
		this.width = w;
		this.height = h;
		const old = new Map(this.nodes.map((n) => [n.id, n]));
		this.nodes = this.ids.map((id, i) => {
			const core = i === 0;
			const home = this.home(id, w, h);
			const prev = old.get(id);
			const keep = prev && this.touched;
			const n: OrbitNode = {
				id,
				x: 0,
				y: 0,
				vx: 0,
				vy: 0,
				hx: 0,
				hy: 0,
				rx: core ? 50 : 72,
				up: core ? 46 : 42,
				down: core ? 66 : this.tall(id),
				core
			};
			n.hx = this.clampX(n, home.x);
			n.hy = this.clampY(n, home.y);
			n.x = this.clampX(n, keep ? prev.x * sx : n.hx);
			n.y = this.clampY(n, keep ? prev.y * sy : n.hy);
			return n;
		});
		if (this.touched) this.wake();
	}

	node(id: string) {
		return this.nodes.find((n) => n.id === id);
	}

	down(id: string, e: PointerEvent) {
		if (e.button !== 0) return;
		const node = this.node(id);
		if (!node) return;
		(e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
		this.drag = { node, dx: node.x - e.clientX, dy: node.y - e.clientY, sx: e.clientX, sy: e.clientY, moved: false, px: e.clientX, py: e.clientY };
		this.suppress = false;
	}

	move(e: PointerEvent) {
		const d = this.drag;
		if (!d) return;
		if (!d.moved) {
			if (Math.hypot(e.clientX - d.sx, e.clientY - d.sy) < DRAG_START) return;
			d.moved = true;
			this.touched = true;
			this.dragging = d.node.id;
		}
		d.node.vx = (e.clientX - d.px) * 0.6;
		d.node.vy = (e.clientY - d.py) * 0.6;
		d.px = e.clientX;
		d.py = e.clientY;
		d.node.x = this.clampX(d.node, e.clientX + d.dx);
		d.node.y = this.clampY(d.node, e.clientY + d.dy);
		this.wake();
	}

	up() {
		const d = this.drag;
		this.drag = null;
		this.dragging = null;
		if (!d?.moved) return;
		this.suppress = true;
		this.wake();
	}

	clickAllowed() {
		const ok = !this.suppress;
		this.suppress = false;
		return ok;
	}

	stop() {
		cancelAnimationFrame(this.frame);
		this.frame = 0;
	}

	private clampX(n: OrbitNode, x: number) {
		return Math.min(this.width - n.rx - MARGIN, Math.max(n.rx + MARGIN, x));
	}

	private clampY(n: OrbitNode, y: number) {
		return Math.min(this.height - n.down - MARGIN, Math.max(n.up + MARGIN, y));
	}

	private wake() {
		if (!this.frame) this.frame = requestAnimationFrame(() => this.tick());
	}

	private tick() {
		this.frame = 0;
		const nodes = this.nodes;
		const held = this.drag?.moved ? this.drag.node : null;
		const fx = new Float64Array(nodes.length);
		const fy = new Float64Array(nodes.length);

		for (const [ia, ib] of this.links) {
			const i = nodes.findIndex((n) => n.id === ia);
			const j = nodes.findIndex((n) => n.id === ib);
			if (i < 0 || j < 0) continue;
			const a = nodes[i];
			const b = nodes[j];
			const rest = Math.hypot(a.hx - b.hx, a.hy - b.hy);
			const dx = a.x - b.x;
			const dy = a.y - b.y;
			const dist = Math.hypot(dx, dy) || 1;
			const f = (dist - rest) * SPRING;
			fx[i] -= (dx / dist) * f;
			fy[i] -= (dy / dist) * f;
			fx[j] += (dx / dist) * f;
			fy[j] += (dy / dist) * f;
		}

		for (let i = 0; i < nodes.length; i++) {
			for (let j = i + 1; j < nodes.length; j++) {
				const a = nodes[i];
				const b = nodes[j];
				const ox = a.rx + b.rx - Math.abs(a.x - b.x);
				const ay = a.y + (a.down - a.up) / 2;
				const by = b.y + (b.down - b.up) / 2;
				const oy = (a.up + a.down + b.up + b.down) / 2 - Math.abs(ay - by);
				if (ox <= 0 || oy <= 0) continue;
				if (ox < oy) {
					const s = Math.sign(a.x - b.x) || 1;
					fx[i] += s * ox * PUSH;
					fx[j] -= s * ox * PUSH;
				} else {
					const s = Math.sign(ay - by) || 1;
					fy[i] += s * oy * PUSH;
					fy[j] -= s * oy * PUSH;
				}
			}
		}

		let energy = 0;
		nodes.forEach((n, i) => {
			if (n === held) return;
			n.vx = (n.vx + fx[i] + (n.hx - n.x) * HOME) * DAMPING;
			n.vy = (n.vy + fy[i] + (n.hy - n.y) * HOME) * DAMPING;
			const x = this.clampX(n, n.x + n.vx);
			const y = this.clampY(n, n.y + n.vy);
			if (x !== n.x + n.vx) n.vx *= -0.4;
			if (y !== n.y + n.vy) n.vy *= -0.4;
			n.x = x;
			n.y = y;
			energy += Math.abs(n.vx) + Math.abs(n.vy) + Math.abs(n.hx - n.x) * HOME + Math.abs(n.hy - n.y) * HOME;
		});

		if (held || energy > REST) this.wake();
	}
}
