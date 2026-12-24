import { t } from '#lib/i18n/index.svelte.ts';
import { greetNick } from '#lib/skins/pseudo/pseudo.svelte.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { isReservedNick, NICK_RE } from '../account.ts';
import { randomNick } from '../nickname.ts';
import type { AccountsStore } from './accountsStore.svelte.ts';

export class NickForm {
	draft = $state('');
	readonly example = randomNick();
	readonly valid = $derived(NICK_RE.test(this.draft.trim()));
	#store: AccountsStore;

	constructor(store: AccountsStore) {
		this.#store = store;
	}

	fill() {
		this.#store.error = null;
		if (!this.draft.trim()) {
			this.draft = this.example;
			return;
		}
		let next = randomNick();
		while (next === this.draft) next = randomNick();
		this.draft = next;
	}

	async add(play = false) {
		const store = this.#store;
		const nick = this.draft.trim();
		if (!store.home || !NICK_RE.test(nick)) {
			store.error = t('accounts.nickRule');
			return;
		}
		if (isReservedNick(nick)) {
			store.error = t('accounts.nickTaken');
			return;
		}
		const wasEmpty = !store.rows.length;
		store.error = null;
		this.draft = '';
		const { nicks } = store.home;
		if (!nicks.includes(nick)) await greetNick(nick);
		await store.save({ nicks: nicks.includes(nick) ? nicks : [...nicks, nick], selectedNick: nick, selectedAccount: null });
		if (play && !store.error) void navigateApp('/');
		else store.goPlayIfFirst(wasEmpty);
	}
}
