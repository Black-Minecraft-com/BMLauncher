export class ContentSelection {
	keys = $state<ReadonlySet<string>>(new Set());

	get count(): number {
		return this.keys.size;
	}

	has(key: string): boolean {
		return this.keys.has(key);
	}

	toggle(key: string, on: boolean) {
		const next = new Set(this.keys);
		if (on) next.add(key);
		else next.delete(key);
		this.keys = next;
	}

	setMany(keys: readonly string[], on: boolean) {
		const next = new Set(this.keys);
		for (const k of keys) {
			if (on) next.add(k);
			else next.delete(k);
		}
		this.keys = next;
	}

	allOf(keys: readonly string[]): boolean {
		return keys.length > 0 && keys.every((k) => this.keys.has(k));
	}

	retain(keys: readonly string[]) {
		const alive = new Set(keys);
		const next = new Set([...this.keys].filter((k) => alive.has(k)));
		if (next.size !== this.keys.size) this.keys = next;
	}

	clear() {
		if (this.keys.size > 0) this.keys = new Set();
	}
}
