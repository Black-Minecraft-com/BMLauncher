export type Strand = { bones: string[]; path: number[][]; freq: number; damp: number; loose: number; limit?: number };

export const STEP = 1 / 40;

const NECK = 24;
const CARRY = 0.75;
const DRAG = 3.5;
const LAG = 0.3;
const LIMIT = 50;
const HEAD_GAP = 0.9;
const BODY_GAP = 0.6;
const BREEZE = 0.05;
const HEAD = { middle: [0, -4, 0], half: [4.5, 4.5, 4.5] };
const BODY = { middle: [0, 6, 0], half: [8, 6, 2.3] };

export const STILL = [1, 0, 0, 0, 1, 0, 0, 0, 1];
export const UPRIGHT = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0];

type Box = typeof HEAD;

const grade = [0, 0, 0];

function gap(box: Box, x: number, y: number, z: number): number {
	const p = [x, y, z];
	const q = p.map((v, k) => Math.abs(v - box.middle[k]) - box.half[k]);
	const side = (k: number) => (p[k] < box.middle[k] ? -1 : 1);
	const out = Math.hypot(...q.map((v) => Math.max(v, 0)));
	if (out > 1e-6) {
		for (let k = 0; k < 3; k++) grade[k] = (Math.max(q[k], 0) / out) * side(k);
		return out;
	}
	const top = q[0] >= q[1] && q[0] >= q[2] ? 0 : q[1] >= q[2] ? 1 : 2;
	for (let k = 0; k < 3; k++) grade[k] = k === top ? side(k) : 0;
	return q[top];
}

export function gust(v: number[]): number[] {
	const m = Math.hypot(v[0], v[1], v[2]);
	if (m < 1e-6) return [0, 0, 0];
	const k = (m <= 1 ? m ** 1.3 : 1 + (1 - Math.exp(1 - m)) * 0.7) / m;
	return [v[0] * k, v[1] * k, v[2] * k];
}

class Lock {
	readonly strand: Strand;
	readonly n: number;
	readonly root: number[];
	readonly rest: number[][] = [];
	readonly long: number[] = [];
	readonly head: number[] = [];
	readonly body: number[] = [];
	readonly side: number[] = [];
	readonly now: number[][];
	readonly was: number[][];
	readonly last: number[][];
	readonly frames: number[][];

	constructor(strand: Strand) {
		this.strand = strand;
		const joints = strand.path.map(([x, y, z]) => [x, NECK - y, z]);
		this.n = joints.length - 1;
		this.root = joints[0];
		for (let i = 1; i <= this.n; i++) {
			const d = joints[i].map((v, k) => v - joints[i - 1][k]);
			const long = Math.max(1e-3, Math.hypot(...d));
			this.long.push(long);
			this.rest.push(d.map((v) => v / long));
			const [x, y, z] = joints[i];
			this.head.push(Math.min(HEAD_GAP, gap(HEAD, x, y, z)));
			this.body.push(Math.min(BODY_GAP, gap(BODY, x, y, z)));
			this.side.push(Math.abs(z) > BODY.half[2] ? Math.sign(z) : 0);
		}
		const copy = () => joints.slice(1).map((p) => [...p]);
		this.now = copy();
		this.was = copy();
		this.last = copy();
		this.frames = joints.map(() => [...STILL]);
	}

	carry(turn: number[]) {
		for (let i = 0; i < this.n; i++) {
			const p = this.now[i];
			const to = [0, 1, 2].map((k) => (turn[k * 3] * p[0] + turn[k * 3 + 1] * p[1] + turn[k * 3 + 2] * p[2] - p[k]) * CARRY);
			const far = Math.hypot(...to);
			const cut = far > DRAG ? DRAG / far : 1;
			for (let k = 0; k < 3; k++) {
				p[k] += to[k] * cut;
				this.was[i][k] += to[k] * cut;
			}
		}
	}

	step(wind: number[], torso: number[]) {
		const { freq, damp, loose, limit = LIMIT } = this.strand;
		const [far, near] = [Math.sin((limit * Math.PI) / 180), Math.cos((limit * Math.PI) / 180)];
		let up = this.root;
		for (let i = 0; i < this.n; i++) {
			const along = this.n === 1 ? 0 : i / (this.n - 1);
			const w = 2 * Math.PI * freq * (1 - LAG * along) * STEP;
			const k = Math.min(0.9, w * w);
			const keep = Math.max(0, 1 - 2 * damp * w);
			const [p, q, long] = [this.now[i], this.was[i], this.long[i]];
			const r = spin(this.frames[i], this.rest[i]);
			for (let c = 0; c < 3; c++) {
				const v = (p[c] - q[c]) * keep;
				q[c] = p[c];
				p[c] += v + k * (up[c] + r[c] * long - p[c] + wind[c] * loose * long);
			}
			this.fit(p, up, long);
			const dot = this.dot(p, up, r, long);
			if (dot < near) {
				const side = [0, 1, 2].map((c) => (p[c] - up[c]) / long - r[c] * dot);
				const m = Math.hypot(...side) || 1;
				for (let c = 0; c < 3; c++) p[c] = up[c] + (r[c] * near + (side[c] / m) * far) * long;
			}
			for (let pass = 0; pass < 3; pass++) {
				this.clear(p, i, torso);
				this.fit(p, up, long);
			}
			arc(this.frames[i], r, p, up, long, this.frames[i + 1]);
			up = p;
		}
	}

	private dot(p: number[], up: number[], r: number[], long: number): number {
		return ((p[0] - up[0]) * r[0] + (p[1] - up[1]) * r[1] + (p[2] - up[2]) * r[2]) / long;
	}

	private fit(p: number[], up: number[], long: number) {
		const m = Math.hypot(p[0] - up[0], p[1] - up[1], p[2] - up[2]) || 1;
		for (let c = 0; c < 3; c++) p[c] = up[c] + ((p[c] - up[c]) / m) * long;
	}

	private clear(p: number[], i: number, b: number[]) {
		const x = b[0] * p[0] + b[1] * p[1] + b[2] * p[2] + b[3];
		const y = b[4] * p[0] + b[5] * p[1] + b[6] * p[2] + b[7];
		const z = b[8] * p[0] + b[9] * p[1] + b[10] * p[2] + b[11];
		let deep = this.body[i] - gap(BODY, x, y, z);
		const side = this.side[i];
		if (side && b[5] > 0.5 && Math.abs(x) < BODY.half[0] && Math.abs(y - BODY.middle[1]) < BODY.half[1]) {
			deep = this.body[i] + BODY.half[2] - side * z;
			grade[0] = grade[1] = 0;
			grade[2] = side;
		}
		if (deep > 0) for (let c = 0; c < 3; c++) p[c] += (b[c] * grade[0] + b[4 + c] * grade[1] + b[8 + c] * grade[2]) * deep;
		const sunk = this.head[i] - gap(HEAD, p[0], p[1], p[2]);
		if (sunk > 0) for (let c = 0; c < 3; c++) p[c] += grade[c] * sunk;
	}

	pose(alpha: number, out: (bone: string, x: number, y: number, z: number) => void) {
		let frame = STILL;
		let up = this.root;
		for (let i = 0; i < this.n; i++) {
			const p = [0, 1, 2].map((c) => this.last[i][c] + (this.now[i][c] - this.last[i][c]) * alpha);
			const long = Math.hypot(p[0] - up[0], p[1] - up[1], p[2] - up[2]) || 1;
			const next = new Array<number>(9);
			arc(frame, spin(frame, this.rest[i]), p, up, long, next);
			const own = (r: number, c: number) => frame[r] * next[c] + frame[3 + r] * next[3 + c] + frame[6 + r] * next[6 + c];
			out(this.strand.bones[i], Math.atan2(own(2, 1), own(2, 2)), Math.asin(Math.max(-1, Math.min(1, -own(2, 0)))), Math.atan2(own(1, 0), own(0, 0)));
			frame = next;
			up = p;
		}
	}
}

function spin(m: number[], v: number[]): number[] {
	return [m[0] * v[0] + m[1] * v[1] + m[2] * v[2], m[3] * v[0] + m[4] * v[1] + m[5] * v[2], m[6] * v[0] + m[7] * v[1] + m[8] * v[2]];
}

function arc(from: number[], r: number[], p: number[], up: number[], long: number, out: number[]) {
	const d = [(p[0] - up[0]) / long, (p[1] - up[1]) / long, (p[2] - up[2]) / long];
	const [x, y, z] = [r[1] * d[2] - r[2] * d[1], r[2] * d[0] - r[0] * d[2], r[0] * d[1] - r[1] * d[0]];
	const c = r[0] * d[0] + r[1] * d[1] + r[2] * d[2];
	const h = 1 / Math.max(0.05, 1 + c);
	const s = [c + x * x * h, x * y * h - z, x * z * h + y, x * y * h + z, c + y * y * h, y * z * h - x, x * z * h - y, y * z * h + x, c + z * z * h];
	for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) out[i * 3 + j] = s[i * 3] * from[j] + s[i * 3 + 1] * from[3 + j] + s[i * 3 + 2] * from[6 + j];
}

export class HairSim {
	readonly locks: Lock[];
	private time = 0;

	constructor(strands: Strand[]) {
		this.locks = strands.map((strand) => new Lock(strand));
	}

	hold() {
		for (const lock of this.locks) lock.now.forEach((p, i) => p.forEach((v, c) => (lock.last[i][c] = v)));
	}

	carry(turn: number[]) {
		for (const lock of this.locks) lock.carry(turn);
	}

	step(wind: number[], torso: number[] = UPRIGHT) {
		this.time += STEP;
		this.locks.forEach((lock, i) => {
			const phase = i * 0.9;
			lock.step([wind[0] + Math.sin(this.time * 1.3 + phase) * BREEZE, wind[1], wind[2] + Math.sin(this.time * 0.9 + phase * 1.7) * BREEZE], torso);
		});
	}

	pose(alpha: number, out: (bone: string, x: number, y: number, z: number) => void) {
		for (const lock of this.locks) lock.pose(alpha, out);
	}
}
