const PIECES = 24;

export const FADE_IN = 3;
export const FADE_OUT = 1.2;

export type Param = Pick<AudioParam, 'cancelScheduledValues' | 'setValueAtTime' | 'linearRampToValueAtTime'>;

const loud = (part: number) => part * part * (3 - 2 * part);

export class Fade {
	readonly #param: Param;
	#from = 0;
	#to = 0;
	#start = 0;
	#length = 0;

	constructor(param: Param) {
		this.#param = param;
		param.setValueAtTime(0, 0);
	}

	at(now: number): number {
		if (now >= this.#start + this.#length) return this.#to;
		return this.#from + (this.#to - this.#from) * Math.max(0, (now - this.#start) / this.#length);
	}

	to(goal: 0 | 1, now: number): number {
		if (goal === this.#to) return Math.max(0, this.#start + this.#length - now);
		const from = this.at(now);
		this.#from = from;
		this.#to = goal;
		this.#start = now;
		this.#length = Math.abs(goal - from) * (goal ? FADE_IN : FADE_OUT);
		this.#param.cancelScheduledValues(now);
		this.#param.setValueAtTime(loud(from) ** 2, now);
		for (let i = 1; i <= PIECES && this.#length > 0; i++) {
			const part = i / PIECES;
			this.#param.linearRampToValueAtTime(loud(from + (goal - from) * part) ** 2, now + this.#length * part);
		}
		return this.#length;
	}
}
