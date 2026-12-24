import { baseOf } from './dye';
import type { Cosmetic } from './catalog';

const KEY = 'cosmetics-seen';

function read(): Set<string> | null {
	try {
		const raw = JSON.parse(localStorage.getItem(KEY) ?? 'null');
		return Array.isArray(raw) ? new Set(raw.filter((id): id is string => typeof id === 'string')) : null;
	} catch {
		return null;
	}
}

class Fresh {
	private seen = read();
	private ready = false;

	ids = $state.raw<ReadonlySet<string>>(new Set());

	init(items: Cosmetic[]) {
		if (this.ready || !items.length) return;
		this.ready = true;
		if (!this.seen) {
			this.seen = new Set(items.map((item) => baseOf(item.id)));
			this.save();
			return;
		}
		const known = this.seen;
		this.ids = new Set(items.map((item) => baseOf(item.id)).filter((id) => !known.has(id)));
	}

	is(item: Cosmetic): boolean {
		return this.ids.has(baseOf(item.id));
	}

	count(items: Cosmetic[]): number {
		return items.reduce((n, item) => n + (this.is(item) ? 1 : 0), 0);
	}

	glimpse(items: Cosmetic[]) {
		const known = this.seen;
		if (!known) return;
		const fresh = items.map((item) => baseOf(item.id)).filter((id) => this.ids.has(id) && !known.has(id));
		if (!fresh.length) return;
		for (const id of fresh) known.add(id);
		this.save();
	}

	private save() {
		try {
			localStorage.setItem(KEY, JSON.stringify([...(this.seen ?? [])]));
		} catch {
			return;
		}
	}
}

export const fresh = new Fresh();
