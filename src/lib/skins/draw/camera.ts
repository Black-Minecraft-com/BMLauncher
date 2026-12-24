import { FOV } from '../fit.ts';
import type { Focus } from './focus.ts';

type Frame = { x: number; y: number; wide: number; high: number };

const FRAMES: Record<Focus, Frame> = {
	all: { x: 0, y: 0.9, wide: 10, high: 19.8 },
	head: { x: 0, y: 12, wide: 7, high: 7 },
	body: { x: 0, y: 2, wide: 6, high: 8.5 },
	arms: { x: 0, y: 2, wide: 11, high: 9 },
	legs: { x: 0, y: -10, wide: 6, high: 8.5 },
	rightArm: { x: -6, y: 2, wide: 4.5, high: 8.5 },
	leftArm: { x: 6, y: 2, wide: 4.5, high: 8.5 },
	rightLeg: { x: -2, y: -10, wide: 4.5, high: 8.5 },
	leftLeg: { x: 2, y: -10, wide: 4.5, high: 8.5 }
};

const HOME = { spin: -0.42, tilt: 0.2 };
const HALF = Math.tan(((FOV / 2) * Math.PI) / 180);
const DEPTH = 4;
const NEAREST = 7;
const clamp = (x: number, min: number, max: number) => Math.max(min, Math.min(max, x));

export class DrawCamera {
	spin = HOME.spin;
	tilt = HOME.tilt;
	zoom = 1;
	panX = 0;
	panY = 0;
	x = 0;
	y = 0;
	distance = 80;
	#aspect = 1;
	#focus: Focus = 'all';
	#home = false;

	resize(aspect: number) {
		this.#aspect = aspect;
	}

	look(focus: Focus) {
		this.#focus = focus;
		this.zoom = 1;
		this.panX = this.panY = 0;
	}

	home() {
		this.zoom = 1;
		this.panX = this.panY = 0;
		this.#home = true;
	}

	turn(dx: number, dy: number) {
		this.#home = false;
		this.spin += dx * 0.011;
		this.tilt = clamp(this.tilt + dy * 0.009, -1.45, 1.45);
	}

	slide(dx: number, dy: number, height: number) {
		const unit = (2 * HALF * this.distance) / Math.max(1, height);
		this.#pan(this.panX + dx * unit, this.panY - dy * unit);
	}

	wheel(delta: number, ndcX: number, ndcY: number) {
		const before = this.#wanted();
		this.zoom = clamp(this.zoom * Math.exp(-delta * 0.0014), 0.7, 8);
		const change = this.#wanted() - before;
		if (this.zoom <= 1) this.panX = this.panY = 0;
		else this.#pan(this.panX + ndcX * change * HALF * this.#aspect, this.panY + ndcY * change * HALF);
	}

	#pan(x: number, y: number) {
		const f = FRAMES[this.#focus];
		this.panX = clamp(x, -f.wide, f.wide);
		this.panY = clamp(y, -f.high, f.high);
	}

	#wanted(): number {
		const f = FRAMES[this.#focus];
		return Math.max(NEAREST, (Math.max(f.high, f.wide / this.#aspect) / HALF) / this.zoom + DEPTH);
	}

	step(dt: number): boolean {
		const f = FRAMES[this.#focus];
		const ease = 1 - Math.pow(0.0001, dt);
		const was = [this.x, this.y, this.distance, this.spin, this.tilt];
		const near = (now: number, want: number) => (Math.abs(want - now) < 0.002 ? want : now + (want - now) * ease);
		this.x = near(this.x, f.x);
		this.y = near(this.y, f.y);
		this.distance = near(this.distance, this.#wanted());
		if (this.#home) {
			const spin = HOME.spin + Math.round((this.spin - HOME.spin) / (Math.PI * 2)) * Math.PI * 2;
			this.spin = near(this.spin, spin);
			this.tilt = near(this.tilt, HOME.tilt);
			this.#home = this.spin !== spin || this.tilt !== HOME.tilt;
		}
		return was[0] !== this.x || was[1] !== this.y || was[2] !== this.distance || was[3] !== this.spin || was[4] !== this.tilt;
	}

	snap() {
		const f = FRAMES[this.#focus];
		this.x = f.x;
		this.y = f.y;
		this.distance = this.#wanted();
	}
}
