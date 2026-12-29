const LINKS = 8;
const STEP = 1 / 120;
const STIFF = 95;
const DAMP = 9;
const DROOP = 0.15;
const HELD = 0.5;
const NEAREST = 0.05;
const FARTHEST = 1.9;

export type Pull = {
	readonly root: number;
	readonly lean: number;
	readonly rise: number;
	readonly spin: number;
	readonly tug?: Tug | null;
};

export type Tug = { readonly lift: number; readonly side: number };

const clamp = (x: number, low: number, high: number) => Math.min(high, Math.max(low, x));

export class Hang {
	readonly angles = new Float64Array(LINKS + 1);
	side = 0;
	stir = 0;
	#speeds = new Float64Array(LINKS + 1);
	#sideSpeed = 0;
	#time = 0;
	#sway = 0;
	#fresh = true;

	get time(): number {
		return this.#time;
	}

	get sway(): number {
		return this.#sway;
	}

	advance(delta: number, pull: Pull) {
		if (this.#fresh) this.#settle(pull);
		const span = clamp(delta, 0, 0.1);
		const steps = Math.ceil(span / STEP);
		for (let i = 0; i < steps; i++) this.#step(span / steps, pull);
	}

	at(share: number): number {
		const spot = clamp(share, 0, 1) * LINKS;
		const i = Math.min(LINKS - 1, Math.floor(spot));
		return this.angles[i] + (this.angles[i + 1] - this.angles[i]) * (spot - i);
	}

	#settle(pull: Pull) {
		this.#fresh = false;
		this.angles[0] = pull.root;
		const down = clamp(-pull.lean, NEAREST, 1.2);
		for (let i = 1; i <= LINKS; i++) this.angles[i] = this.angles[i - 1] + (down - this.angles[i - 1]) * DROOP;
	}

	#step(dt: number, pull: Pull) {
		this.#time += dt;
		const root = this.angles[0];
		this.angles[0] = pull.root;
		const rush = Math.min(1, (Math.abs(pull.root - root) / dt) * 0.25 + Math.abs(pull.rise) * 0.03 + Math.abs(pull.spin) * 0.12);
		this.stir += (rush - this.stir) * (1 - Math.exp(-dt * (rush > this.stir ? 8 : 1.6)));
		this.#sway += dt * (2.1 + this.stir * 0.6);
		const { tug } = pull;
		const down = tug ? clamp(tug.lift, NEAREST, FARTHEST) : clamp(-pull.lean, NEAREST, 1.2) + Math.min(0.75, Math.abs(pull.spin) * 0.11) + clamp(-pull.rise * 0.03, -0.1, 0.8);
		for (let i = 1; i <= LINKS; i++) {
			const above = this.angles[i - 1];
			const wish = above + (down - above) * (tug ? HELD : DROOP);
			this.#speeds[i] += ((wish - this.angles[i]) * STIFF - this.#speeds[i] * DAMP) * dt;
			this.angles[i] += this.#speeds[i] * dt;
			const held = clamp(this.angles[i], Math.min(NEAREST, pull.root), FARTHEST);
			if (held !== this.angles[i]) this.#speeds[i] = 0;
			this.angles[i] = held;
		}
		this.#sideSpeed += ((clamp(tug ? tug.side : -pull.spin * 0.09, -0.4, 0.4) - this.side) * 60 - this.#sideSpeed * 7) * dt;
		this.side += this.#sideSpeed * dt;
	}
}
