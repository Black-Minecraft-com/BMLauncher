const CALM = 2500;

export class GameWatch {
	readonly #count: () => Promise<number>;
	readonly #tell: (busy: boolean) => void;
	readonly #calm: number;
	#busy = true;
	#launching = false;
	#turn = 0;
	#timer: ReturnType<typeof setTimeout> | undefined;

	constructor(count: () => Promise<number>, tell: (busy: boolean) => void, calm = CALM) {
		this.#count = count;
		this.#tell = tell;
		this.#calm = calm;
	}

	launching(on: boolean) {
		this.#launching = on;
		if (on) this.#hush();
		else void this.look();
	}

	async look() {
		const turn = ++this.#turn;
		const games = await this.#count().catch(() => null);
		if (turn !== this.#turn || games === null) return;
		if (games > 0 || this.#launching) this.#hush();
		else this.#free();
	}

	stop() {
		this.#turn++;
		clearTimeout(this.#timer);
	}

	#hush() {
		clearTimeout(this.#timer);
		this.#timer = undefined;
		this.#set(true);
	}

	#free() {
		if (!this.#busy || this.#timer) return;
		this.#timer = setTimeout(() => {
			this.#timer = undefined;
			this.#set(false);
		}, this.#calm);
	}

	#set(busy: boolean) {
		if (this.#busy === busy) return;
		this.#busy = busy;
		this.#tell(busy);
	}
}
