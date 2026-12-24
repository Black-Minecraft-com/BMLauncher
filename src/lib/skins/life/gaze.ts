import { clamp } from './ease';

const LEAD = 0.9;
const RELEASE = 3.2;
const RETURN = 1.8;

export class Gaze {
	x = 0;
	y = 0;
	weight = 1;
	#wantX = 0;
	#wantY = 0;

	look(x: number, y: number) {
		this.#wantX = clamp(x, -1, 1);
		this.#wantY = clamp(y, -1, 1);
	}

	forget() {
		this.#wantX = 0;
		this.#wantY = 0;
	}

	advance(delta: number, busy: boolean, untilNext: number) {
		const step = Math.min(delta, 0.1);
		const ease = 1 - Math.pow(0.0025, step);
		this.x += (this.#wantX - this.x) * ease;
		this.y += (this.#wantY - this.y) * ease;
		const target = busy ? 0 : clamp(untilNext / LEAD, 0, 1);
		const rate = target < this.weight ? RELEASE : RETURN;
		this.weight += (target - this.weight) * (1 - Math.exp(-step * rate));
	}
}
