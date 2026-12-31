import { intlTag, t } from '#lib/i18n/index.svelte.ts';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { createHomeScreen, type HomePersistDto } from '#lib/packages/home/index.ts';
import { listMicrosoftAccounts, OFFLINE_ALLOWED, type MicrosoftAccount } from '../account.ts';
import { errorText, rawError } from '../home/describe.ts';
import { hiddenAccounts } from './hiddenAccounts.svelte.ts';
import { inMyOrder } from './accountOrder.svelte.ts';
import { PERSIST_EVENT } from '../library.svelte.ts';

export type AccountRow = { key: string; name: string; kind: 'microsoft' | 'ely' | 'offline'; uuid?: string; active: boolean };

export type SignInCode = { code: string; url: string; expiresIn: number };

export class AccountsStore {
	home = $state<HomePersistDto | null>(null);
	error = $state<string | null>(null);
	loggingIn = $state(false);
	code = $state<SignInCode | null>(null);
	copied = $state(false);
	#accounts = $state<MicrosoftAccount[]>([]);
	#screen = createHomeScreen();
	readonly rows = $derived.by((): AccountRow[] => {
		const { home } = this;
		const selected = home?.selectedAccount ?? null;
		const list: AccountRow[] = this.#accounts.map((a) => ({ key: `acc:${a.uuid}`, name: a.name, kind: a.kind, uuid: a.uuid, active: selected === a.uuid }));
		if (OFFLINE_ALLOWED && home) {
			for (const nick of home.nicks) list.push({ key: `nick:${nick}`, name: nick, kind: 'offline', active: !selected && home.selectedNick === nick });
		}
		return inMyOrder(list);
	});

	pick(row: AccountRow) {
		if (row.kind === 'offline') void this.save({ selectedNick: row.name, selectedAccount: null });
		else if (row.uuid) void this.save({ selectedAccount: row.uuid });
	}

	async hide(row: AccountRow, on: boolean) {
		this.error = null;
		try {
			await hiddenAccounts.set(row, on);
			window.dispatchEvent(new Event(PERSIST_EVENT));
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async remove(row: AccountRow) {
		if (hiddenAccounts.has(row.key)) await this.hide(row, false);
		if (row.kind === 'offline') this.#removeNick(row.name);
		else if (row.uuid) void this.#removeAccount(row.uuid);
	}

	async save(patch: Partial<HomePersistDto>) {
		if (!this.home) return;
		this.home = { ...this.home, ...patch };
		try {
			await this.#screen.savePersist($state.snapshot(this.home));
			window.dispatchEvent(new Event(PERSIST_EVENT));
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async reload() {
		this.home = await this.#screen.loadPersist();
		this.#accounts = await listMicrosoftAccounts();
		window.dispatchEvent(new Event(PERSIST_EVENT));
	}

	async start() {
		try {
			await this.reload();
		} catch (e) {
			this.error = errorText(e);
		}
	}

	goPlayIfFirst(wasEmpty: boolean) {
		if (wasEmpty && !this.error && this.rows.length && location.pathname.startsWith('/accounts')) void navigateApp('/');
	}

	async copyCode() {
		if (this.code) this.copied = await navigator.clipboard.writeText(this.code.code).then(() => true, () => false);
	}

	async loginByCode() {
		const { listen } = await import('@tauri-apps/api/event');
		const stop = await listen<SignInCode>('account-code', (e) => {
			this.code = e.payload;
			void this.copyCode();
		});
		try {
			await this.#signIn(() => invoke('accounts_login_code'));
		} finally {
			stop();
			this.code = null;
			this.copied = false;
		}
	}

	login() {
		return this.#signIn(() =>
			invoke('accounts_login', {
				page: {
					lang: intlTag(),
					okTitle: t('authPage.okTitle'),
					okText: t('authPage.okText'),
					okPixel: t('authPage.okPixel'),
					failTitle: t('authPage.failTitle'),
					failText: t('authPage.failText'),
					failPixel: t('authPage.failPixel'),
					close: t('authPage.close')
				}
			})
		);
	}

	async #signIn(enter: () => Promise<unknown>) {
		if (this.loggingIn) return;
		const wasEmpty = !this.rows.length;
		this.error = null;
		this.loggingIn = true;
		try {
			await enter();
			await this.reload();
			this.goPlayIfFirst(wasEmpty);
		} catch (e) {
			if (rawError(e) !== 'Вход отменён.') this.error = errorText(e);
		} finally {
			this.loggingIn = false;
		}
	}

	cancelLogin() {
		void invoke('accounts_login_cancel').catch(() => {});
	}

	async #removeAccount(uuid: string) {
		this.error = null;
		try {
			await invoke('accounts_remove', { uuid });
			await this.reload();
		} catch (e) {
			this.error = errorText(e);
		}
	}

	#removeNick(nick: string) {
		if (!this.home) return;
		const { selectedNick } = this.home;
		const nicks = this.home.nicks.filter((n) => n !== nick);
		void this.save({ nicks, selectedNick: selectedNick === nick ? (nicks[0] ?? null) : selectedNick });
	}
}
