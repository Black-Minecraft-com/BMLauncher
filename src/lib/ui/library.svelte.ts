import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import type { HomePersistDto } from '#lib/packages/home/index.ts';
import { InstancesFacade, type InstanceCategoryDto, type InstanceListRowDto } from '#lib/packages/instances/index.ts';
import { applyStreamer } from './streamer.svelte';
import { activeAccount, listMicrosoftAccounts, OFFLINE_ALLOWED, type ActiveAccount, type MicrosoftAccount } from './account';
import { inMyOrder } from './accounts/accountOrder.svelte.ts';
import { hiddenAccounts } from './accounts/hiddenAccounts.svelte.ts';

export const PERSIST_EVENT = 'blau-home-persist-updated';

export type AccountChoice = { key: string; name: string; kind: 'microsoft' | 'ely' | 'offline'; uuid?: string };

class Library {
	rows = $state<InstanceListRowDto[]>([]);
	categories = $state<InstanceCategoryDto[]>([]);
	accounts = $state<MicrosoftAccount[]>([]);
	home = $state<HomePersistDto | null>(null);
	ready = $state(false);

	private readonly instances = new InstancesFacade();
	private started = false;
	private asked = 0;

	get account(): ActiveAccount | null {
		return this.home ? activeAccount(this.home, this.accounts) : null;
	}

	get recent(): InstanceListRowDto[] {
		return [...this.rows]
			.filter((r) => r.lastPlayed || r.isFavorite || r.kind === 'copy')
			.sort((a, b) => (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0) || Number(b.isFavorite) - Number(a.isFavorite));
	}

	get lastPlayed(): InstanceListRowDto | null {
		return [...this.rows].filter((r) => r.lastPlayed).sort((a, b) => (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0))[0] ?? null;
	}

	async refreshInstances() {
		const turn = ++this.asked;
		const lib = await this.instances.loadLibrary();
		if (turn !== this.asked) return;
		this.rows = [...lib.rows];
		this.categories = [...lib.categories];
	}

	async refresh() {
		if (!isTauriAvailable()) return;
		const [, home, accounts] = await Promise.all([
			this.refreshInstances().catch(() => {}),
			invoke<HomePersistDto>('home_load').catch(() => null),
			listMicrosoftAccounts()
		]);
		if (home) {
			this.home = home;
			applyStreamer(!!home.streamerMode);
			hiddenAccounts.sync(home.hiddenAccounts ?? [], accounts);
		}
		this.accounts = accounts;
		this.ready = true;
	}

	async chooseAccount(choice: { uuid: string } | { nick: string }) {
		if (!this.home) return;
		const next: HomePersistDto =
			'uuid' in choice
				? { ...this.home, selectedAccount: choice.uuid }
				: { ...this.home, selectedAccount: null, selectedNick: choice.nick };
		this.home = next;
		await invoke('home_save', { state: next }).catch(() => {});
		window.dispatchEvent(new Event(PERSIST_EVENT));
	}

	people(): AccountChoice[] {
		return inMyOrder<AccountChoice>([
			...this.accounts.map((a) => ({ key: `acc:${a.uuid}`, name: a.name, kind: a.kind, uuid: a.uuid })),
			...this.offlineNicks().map((nick) => ({ key: `nick:${nick}`, name: nick, kind: 'offline' as const }))
		]);
	}

	offlineNicks(): string[] {
		return OFFLINE_ALLOWED ? (this.home?.nicks ?? []) : [];
	}

	start() {
		if (this.started || !isTauriAvailable()) return;
		this.started = true;
		void this.refresh();
		void invoke<number>('instances_backfill_icons')
			.then((n) => (n > 0 ? this.refresh() : undefined))
			.catch(() => {});
		window.addEventListener(PERSIST_EVENT, () => void this.refresh());
		void import('@tauri-apps/api/event').then(({ listen }) => listen('play-stats-changed', () => void this.refresh()));
	}
}

export const library = new Library();
