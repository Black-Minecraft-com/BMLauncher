import { STEPS, type Note, type Score } from './score.ts';

type Play = (note: Note, at: number, length: number) => void;

type Pace = { start: number; size: number };

const PAUSE = 2;

export class Player {
	readonly tune: Score;
	readonly #play: Play;
	readonly #drop: (after: number) => void;
	readonly #paced: (speed: number) => void;
	#speed: number;
	#start = 0;
	#step = 0;
	#before: Pace | null = null;
	#turnsAt = 0;

	constructor(tune: Score, speed: number, paced: (speed: number) => void, play: Play, drop: (after: number) => void) {
		this.tune = tune;
		this.#speed = speed;
		this.#paced = paced;
		this.#play = play;
		this.#drop = drop;
	}

	get stepTime(): number {
		return 60 / this.tune.bpm / 4 / this.#speed;
	}

	get over(): boolean {
		return this.#step >= this.tune.bars * STEPS;
	}

	get endsAt(): number {
		return this.#start + this.tune.bars * STEPS * this.stepTime;
	}

	start(at: number) {
		this.#start = at;
	}

	pace(speed: number, now: number) {
		if (speed === this.#speed) return;
		const turn = this.#start + this.#step * this.stepTime;
		if (now >= this.#turnsAt) this.#before = { start: this.#start, size: this.stepTime };
		this.#turnsAt = turn;
		this.#speed = speed;
		this.#start = turn - this.#step * this.stepTime;
		this.#paced(speed);
	}

	fill(now: number, until: number) {
		const size = this.stepTime;
		const late = Math.floor((now - this.#start) / size);
		if (late > this.#step) this.#step = Math.min(late, this.tune.bars * STEPS);
		while (!this.over && this.#start + this.#step * size < until) {
			const step = this.#step % STEPS;
			const swing = step % 4 === 2 ? this.tune.swing * size : 0;
			const at = Math.max(now, this.#start + this.#step * size + swing);
			for (const note of this.tune.notes(Math.floor(this.#step / STEPS), step)) this.#play(note, at, note.steps * size);
			this.#step++;
		}
	}

	finished(now: number): boolean {
		return now > this.endsAt + PAUSE;
	}

	#steps(now: number): number {
		const { start, size } = this.#before && now < this.#turnsAt ? this.#before : { start: this.#start, size: this.stepTime };
		return (now - start) / size;
	}

	stepAt(now: number): number {
		return Math.max(0, this.#steps(now));
	}

	hold() {
		return;
	}

	go() {
		return;
	}

	beat(now: number): number | null {
		const beat = this.#steps(now) / 4;
		return beat >= 0 && now < this.endsAt ? beat : null;
	}

	drop(after = 0) {
		this.#drop(after);
	}
}
