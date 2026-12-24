import type { IconChoice } from './iconManifest.ts';

export type RecentStorage = {
	getItem(key: string): string | null;
	setItem(key: string, value: string): void;
};

export const RECENT_LIMIT = 8;

const STORE_KEY = 'instance-icon-recents';

export class RecentIcons {
	private readonly storage: RecentStorage | null;
	private items: IconChoice[];

	constructor(storage: RecentStorage | null) {
		this.storage = storage;
		this.items = this.read();
	}

	get list(): readonly IconChoice[] {
		return this.items;
	}

	push(choice: IconChoice) {
		const rest = this.items.filter((x) => !(x.background === choice.background && x.symbol === choice.symbol));
		this.items = [{ background: choice.background, symbol: choice.symbol }, ...rest].slice(0, RECENT_LIMIT);
		this.write();
	}

	private read(): IconChoice[] {
		try {
			const raw = this.storage?.getItem(STORE_KEY);
			if (!raw) return [];
			const data = JSON.parse(raw);
			if (!Array.isArray(data)) return [];
			return data
				.filter((x): x is IconChoice => !!x && typeof x.background === 'string' && typeof x.symbol === 'string')
				.slice(0, RECENT_LIMIT);
		} catch {
			return [];
		}
	}

	private write() {
		try {
			this.storage?.setItem(STORE_KEY, JSON.stringify(this.items));
		} catch {
			void 0;
		}
	}
}
