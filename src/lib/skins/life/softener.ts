import { TAU } from './ease';

export class Softener {
	#held = new Map<string, number>();
	#pull = 1;

	advance(delta: number) {
		this.#pull = 1 - Math.pow(0.00002, Math.min(delta, 0.1));
	}

	to(key: string, target: number): number {
		const prev = this.#held.get(key);
		const value = prev === undefined ? target : prev + (target - prev) * this.#pull;
		this.#held.set(key, value);
		return value;
	}

	unwind(key: string) {
		const held = this.#held.get(key) ?? 0;
		this.#held.set(key, held - Math.round(held / TAU) * TAU);
	}
}
