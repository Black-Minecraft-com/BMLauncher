import { t } from '#lib/i18n/index.svelte.ts';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText, rawError } from '../home/describe.ts';
import type { AccountsStore } from './accountsStore.svelte.ts';

export class ElyForm {
	user = $state('');
	pass = $state('');
	code = $state('');
	needCode = $state(false);
	busy = $state(false);
	#store: AccountsStore;

	constructor(store: AccountsStore) {
		this.#store = store;
	}

	async login() {
		const wasEmpty = !this.#store.rows.length;
		this.#store.error = null;
		this.busy = true;
		try {
			await invoke('accounts_ely_login', { username: this.user, password: this.pass, totp: this.needCode ? this.code : null });
			this.#clear();
			await this.#store.reload();
			this.#store.goPlayIfFirst(wasEmpty);
		} catch (e) {
			if (rawError(e) === 'ELY_TWO_FACTOR') {
				this.needCode = true;
				this.#store.error = t('accounts.ely.needCode');
			} else this.#store.error = errorText(e);
		} finally {
			this.busy = false;
		}
	}

	#clear() {
		this.user = '';
		this.pass = '';
		this.code = '';
		this.needCode = false;
	}
}
