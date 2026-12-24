type Step<T, N> = { state: T; note: N | null };
export type Moment<T, N> = { state: T; note: N | null; at: number };

export class History<T, N = never> {
	#past: Step<T, N>[] = [];
	#future: Step<T, N>[] = [];
	#most: number;

	constructor(most = 120) {
		this.#most = most;
	}

	get canUndo() {
		return this.#past.length > 0;
	}

	get canRedo() {
		return this.#future.length > 0;
	}

	get at() {
		return this.#past.length;
	}

	push(before: T, note: N | null = null) {
		this.#past.push({ state: before, note });
		if (this.#past.length > this.#most) this.#past.shift();
		this.#future = [];
	}

	undo(now: T): T | null {
		const before = this.#past.pop();
		if (!before) return null;
		this.#future.push({ state: now, note: before.note });
		return before.state;
	}

	redo(now: T): T | null {
		const after = this.#future.pop();
		if (!after) return null;
		this.#past.push({ state: now, note: after.note });
		return after.state;
	}

	jump(at: number, now: T): T | null {
		let state: T | null = null;
		while (this.at > at && this.canUndo) state = this.undo(state ?? now);
		while (this.at < at && this.canRedo) state = this.redo(state ?? now);
		return state;
	}

	timeline(now: T): Moment<T, N>[] {
		const later = this.#future.toReversed();
		const states = [...this.#past.map((s) => s.state), now, ...later.map((s) => s.state)];
		const notes = [null, ...this.#past.map((s) => s.note), ...later.map((s) => s.note)];
		return states.map((state, at) => ({ state, note: notes[at], at }));
	}

	clear() {
		this.#past = [];
		this.#future = [];
	}
}
