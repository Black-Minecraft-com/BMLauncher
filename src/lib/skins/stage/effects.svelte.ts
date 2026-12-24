export type Fx = {
	id: number;
	x: number;
	y: number;
	kind: 'spark' | 'dmg' | 'crit' | 'combo' | 'stars' | 'bubble' | 'wind';
	text?: string;
	dx?: number;
	dy?: number;
	hue?: number;
	rot?: number;
};

export class StageEffects {
	list = $state<Fx[]>([]);
	#lastId = 0;
	#timers = new Set<ReturnType<typeof setTimeout>>();

	add(items: Omit<Fx, 'id'>[], ttl: number) {
		const made = items.map((it) => ({ ...it, id: ++this.#lastId }));
		this.list = [...this.list, ...made];
		const ids = new Set(made.map((m) => m.id));
		const timer = setTimeout(() => {
			this.#timers.delete(timer);
			this.list = this.list.filter((e) => !ids.has(e.id));
		}, ttl);
		this.#timers.add(timer);
	}

	dispose() {
		for (const timer of this.#timers) clearTimeout(timer);
		this.#timers.clear();
	}
}
