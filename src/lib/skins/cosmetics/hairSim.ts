export type Strand = { bones: string[]; path: number[][]; freq: number; damp: number; loose: number; limit?: number };

export const STEP = 1 / 40;

const NECK = 24;
const CARRY = 0.8;
const TRAIL = 0.9;
const LAG = 0.42;
const LIMIT = 56;
const CALM = 0.38;
const ROOT = 0.55;
const FOLLOW = 0.7;
const YIELD = 0.3;
const RISE = 0.04;
const HEAD_GAP = 0.9;
const BODY_GAP = 0.6;
const BREEZE = 0.115;
const RIPPLE = 0.8;
const GAIN = 2.2;
const FLAP = 0.85;
const BEAT = 10;
const SURGE = 0.32;
const ROLL = 0.12;
const KINK = 0.42;
const SNAP = 0.85;
const FORCE = 2.5;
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
	readonly bend: number[][];
	readonly pace: number[][];
	readonly last: number[][];
	readonly lean: number[][];
	readonly push: number[][];
	readonly most: number;
	readonly whole: number;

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
		this.bend = this.rest.map(() => [0, 0, 0]);
		this.pace = this.rest.map(() => [0, 0, 0]);
		this.lean = this.rest.map(() => [0, 0, 0]);
		this.push = this.rest.map(() => [0, 0, 0]);
		this.last = copy();
		this.whole = Math.max(4, this.long.reduce((sum, v) => sum + v, 0));
		this.most = Math.tan((Math.min(LIMIT, strand.limit ?? LIMIT) * Math.PI) / 180);
	}

	carry(turn: number[]) {
		const h = this.root;
		const drift = [0, 1, 2].map((k) => ((turn[k * 3] * h[0] + turn[k * 3 + 1] * h[1] + turn[k * 3 + 2] * h[2] - h[k]) * TRAIL) / this.whole);
		for (let i = 0; i < this.n; i++) {
			const [o, r] = [this.bend[i], this.rest[i]];
			const d = r.map((v, k) => v + o[k]);
			const share = this.share(i);
			for (let k = 0; k < 3; k++) o[k] += (turn[k * 3] * d[0] + turn[k * 3 + 1] * d[1] + turn[k * 3 + 2] * d[2] - d[k]) * CARRY * share + drift[k] * share;
			this.hem(o);
		}
	}

	step(wind: number[], torso: number[], time: number) {
		const { freq, damp, loose } = this.strand;
		this.give();
		const gale = Math.hypot(wind[0], wind[2]);
		const shove = [0, 0, 0];
		const stuck = [0, 0, 0];
		let up = this.root;
		for (let i = 0; i < this.n; i++) {
			const w = 2 * Math.PI * freq * (1 - LAG * this.along(i)) * STEP;
			const k = Math.min(0.9, w * w);
			const keep = Math.max(0, 1 - 2 * (CALM + damp * 0.5) * w);
			const [p, o, v, r, long] = [this.now[i], this.bend[i], this.pace[i], this.rest[i], this.long[i]];
			const pull = loose * GAIN * this.share(i);
			const strength = FLAP * Math.min(1.5, gale);
			const flap = Math.sin(time * BEAT - i * RIPPLE * 1.6) * strength;
			const swing = Math.sin(time * BEAT * 0.6 - i * RIPPLE) * strength * 0.6;
			const surge = 1 + Math.sin(time * 3.1 - i * 0.5) * SURGE;
			const blow = [wind[0] * surge + Math.sin(time * 1.3 - i * RIPPLE) * BREEZE + swing, wind[1] + flap, wind[2] * surge + Math.sin(time * 0.9 - i * RIPPLE) * BREEZE];
			const strong = Math.hypot(blow[0], blow[1], blow[2]) * pull;
			const soft = strong > 1e-6 ? (this.most * Math.tanh(strong / this.most) * pull) / strong : 0;
			for (let c = 0; c < 3; c++) {
				v[c] = v[c] * keep + k * (blow[c] * soft - o[c]);
				o[c] += v[c];
			}
			this.hem(o);
			for (let c = 0; c < 3; c++) p[c] = up[c] + r[c] + o[c] + this.lean[i][c] + shove[c];
			this.fit(p, up, long);
			this.ease(p, up, i, KINK);
			const free = [...p];
			for (let pass = 0; pass < 3; pass++) {
				this.clear(p, i, torso);
				this.fit(p, up, long);
				if (pass === 2) for (let c = 0; c < 3; c++) stuck[c] = p[c];
				this.ease(p, up, i, pass < 2 ? KINK : SNAP);
			}
			for (let c = 0; c < 3; c++) {
				this.push[i][c] = (p[c] - free[c]) / long;
				if (i > 0) this.push[i - 1][c] += ((stuck[c] - p[c]) / long) * FORCE;
				shove[c] = (shove[c] + this.push[i][c]) * FOLLOW;
			}
			up = p;
		}
	}

	private give() {
		const need = [0, 0, 0];
		for (let i = this.n - 1; i >= 0; i--) {
			for (let c = 0; c < 3; c++) {
				need[c] = need[c] * FOLLOW + this.push[i][c];
				this.lean[i][c] += need[c] * YIELD - this.lean[i][c] * RISE;
			}
		}
	}

	private along(i: number): number {
		return this.n === 1 ? 0 : i / (this.n - 1);
	}

	private share(i: number): number {
		return ROOT + (1 - ROOT) * this.along(i);
	}

	private hem(o: number[]) {
		const m = Math.hypot(o[0], o[1], o[2]);
		if (m > this.most) for (let c = 0; c < 3; c++) o[c] *= this.most / m;
	}

	private fit(p: number[], up: number[], long: number) {
		const m = Math.hypot(p[0] - up[0], p[1] - up[1], p[2] - up[2]) || 1;
		for (let c = 0; c < 3; c++) p[c] = up[c] + ((p[c] - up[c]) / m) * long;
	}

	private ease(p: number[], up: number[], i: number, most: number) {
		if (i === 0) return;
		const [r, q, long] = [this.rest[i], this.rest[i - 1], this.long[i]];
		const from = i === 1 ? this.root : this.now[i - 2];
		const base = [0, 1, 2].map((c) => (up[c] - from[c]) / this.long[i - 1] - q[c]);
		const off = [0, 1, 2].map((c) => (p[c] - up[c]) / long - r[c] - base[c]);
		const m = Math.hypot(off[0], off[1], off[2]);
		if (m <= most) return;
		for (let c = 0; c < 3; c++) p[c] = up[c] + (r[c] + base[c] + (off[c] / m) * most) * long;
		this.fit(p, up, long);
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
		this.locks.forEach((lock, i) => lock.step(wind, torso, this.time + i * ROLL));
	}

	pose(alpha: number, out: (bone: string, x: number, y: number, z: number) => void) {
		for (const lock of this.locks) lock.pose(alpha, out);
	}
}
