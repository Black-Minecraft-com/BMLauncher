import type { ActiveAccount } from '#lib/ui/account.ts';
import { accountKey } from '#lib/ui/accountKey.ts';
import type { Profile, Variant } from './api.ts';

export type Skin = { url: string | null; variant: Variant; cape: string | null };

export type Book = Record<string, Skin>;

export type Shelf = { read: () => string | null; write: (raw: string) => void };

const RETRY_SECONDS = [5, 15, 60, 300];

export function retryDelay(failures: number): number {
	return RETRY_SECONDS[Math.min(failures, RETRY_SECONDS.length - 1)] * 1000;
}

export function skinOf(profile: Profile): Skin {
	return {
		url: profile.skinDataUrl,
		variant: profile.skinVariant,
		cape: profile.capes.find((c) => c.active)?.dataUrl ?? null
	};
}

function genuine(key: string, skin: Skin | null): boolean {
	return /^(ms|ely):[0-9a-f-]{32,36}$/i.test(key) && !!skin && (skin.url === null || (typeof skin.url === 'string' && skin.url.startsWith('data:')));
}

function open(raw: string | null): { last: string; byAccount: Book } {
	try {
		const saved = JSON.parse(raw ?? 'null');
		if (saved && typeof saved.last === 'string' && saved.byAccount && typeof saved.byAccount === 'object') {
			const kept = Object.entries(saved.byAccount as Book).filter(([key, skin]) => genuine(key, skin));
			return { last: saved.last, byAccount: Object.fromEntries(kept) };
		}
	} catch {
		return { last: '', byAccount: {} };
	}
	return { last: '', byAccount: {} };
}

export class SkinKeeper {
	book: Book;
	last: string;

	private readonly fresh = new Set<string>();
	private readonly flights = new Map<string, Promise<boolean>>();

	private readonly shelf: Shelf;
	private readonly fetch: (account: ActiveAccount) => Promise<Skin>;
	private readonly changed: (book: Book) => void;

	constructor(shelf: Shelf, fetch: (account: ActiveAccount) => Promise<Skin>, changed: (book: Book) => void) {
		this.shelf = shelf;
		this.fetch = fetch;
		this.changed = changed;
		const { last, byAccount } = open(shelf.read());
		this.last = last;
		this.book = byAccount;
	}

	private save() {
		this.shelf.write(JSON.stringify({ last: this.last, byAccount: this.book }));
	}

	choose(key: string) {
		if (this.last === key) return;
		this.last = key;
		this.save();
	}

	put(account: ActiveAccount | null, skin: Skin) {
		const key = accountKey(account);
		if (!genuine(key, skin)) return;
		this.flights.delete(key);
		this.fresh.add(key);
		const old = this.book[key];
		if (old && old.url === skin.url && old.variant === skin.variant && old.cape === skin.cape) return;
		this.book = { ...this.book, [key]: skin };
		this.save();
		this.changed(this.book);
	}

	ask(account: ActiveAccount | null, again = false): Promise<boolean> {
		if (!account || account.kind === 'offline' || !account.uuid) return Promise.resolve(true);
		const key = accountKey(account);
		const flying = this.flights.get(key);
		if (flying) return flying;
		if (!again && this.fresh.has(key)) return Promise.resolve(true);
		const flight: Promise<boolean> = this.fetch(account).then(
			(skin) => {
				if (this.flights.get(key) === flight) this.put(account, skin);
				return true;
			},
			() => {
				if (this.flights.get(key) !== flight) return true;
				this.flights.delete(key);
				return false;
			}
		);
		this.flights.set(key, flight);
		return flight;
	}
}
