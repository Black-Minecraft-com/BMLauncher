import type { ActiveAccount } from '#lib/ui/account.ts';
import { accountKey } from '#lib/ui/accountKey.ts';
import { defaultUrl, greeterUrl, skinsApi, type Variant } from './api';
import { nickFaces, pseudo } from './pseudo/pseudo.svelte.ts';
import { SkinKeeper, retryDelay, skinOf, type Book, type Skin } from './keeper';

const CACHE_KEY = 'skin-cache';
const SIGNED_IN = /^(ms|ely):/;

const shelf = {
	read: () => localStorage.getItem(CACHE_KEY),
	write: (raw: string) => {
		try {
			localStorage.setItem(CACHE_KEY, raw);
		} catch {
			return;
		}
	}
};

async function fetchSkin(account: ActiveAccount): Promise<Skin> {
	if (account.kind === 'ely') return skinOf(await skinsApi.ely(account.name));
	const profile = await skinsApi.profile(account.uuid ?? '');
	if (!profile.skinDataUrl) throw new Error('skin');
	return skinOf(profile);
}

class CurrentSkin {
	private keeper = new SkinKeeper(shelf, fetchSkin, (book) => (this.book = book));
	private book = $state.raw<Book>(this.keeper.book);
	private owner = $state(this.keeper.last);
	private retry: ReturnType<typeof setTimeout> | undefined;

	private readonly own = $derived<Skin | undefined>(this.book[this.owner]);

	readonly url = $derived(pseudo.worn?.url ?? this.own?.url ?? (SIGNED_IN.test(this.owner) || pseudo.bare ? defaultUrl('steve', 'classic') : greeterUrl()));
	readonly variant = $derived<Variant>(pseudo.worn?.variant ?? (this.own?.url ? this.own.variant : 'classic'));
	readonly cape = $derived(this.own?.cape ?? null);

	known(account: ActiveAccount): Skin | undefined {
		return this.book[accountKey(account)];
	}

	ask(account: ActiveAccount) {
		void this.keeper.ask(account);
	}

	set(account: ActiveAccount | null, url: string, variant: Variant, cape: string | null) {
		this.keeper.put(account, { url, variant, cape });
	}

	sync(account: ActiveAccount | null, again = false) {
		const key = accountKey(account);
		if (key === this.owner && this.retry !== undefined && !again) return;
		this.owner = key;
		this.keeper.choose(key);
		clearTimeout(this.retry);
		this.retry = undefined;
		void this.attempt(account, key, 0, again);
	}

	private async attempt(account: ActiveAccount | null, key: string, failures: number, again: boolean) {
		const done = await this.keeper.ask(account, again);
		if (done || key !== this.owner || this.retry !== undefined) return;
		this.retry = setTimeout(() => {
			this.retry = undefined;
			void this.attempt(account, key, failures + 1, again);
		}, retryDelay(failures));
	}
}

export const currentSkin = new CurrentSkin();

export function skinUrlForNick(nick: string): string {
	return nickFaces.get(nick) ?? greeterUrl();
}
