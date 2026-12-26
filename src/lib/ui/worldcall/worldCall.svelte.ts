import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import type { LaunchVanillaOutcomeDto } from '#lib/packages/home/index.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { t } from '#lib/i18n/index.svelte.ts';
import { isLicensed } from '../account.ts';
import { errorText } from '../home/describe.ts';
import { library } from '../library.svelte.ts';
import { shortcutLauncher } from '../shortcut/shortcutLaunch.svelte.ts';
import { logUi } from '../uiLog.ts';

export const WORLD_CALL: boolean = true;

const AUTO_KEY = 'world-call-auto';

function readAuto(): boolean {
	try {
		return localStorage.getItem(AUTO_KEY) !== 'off';
	} catch {
		return true;
	}
}

export type HostGuest = { id: string; nick: string; place: 'knocking' | 'here' | 'away' };

export type HostView = {
	rowId: string;
	label: string;
	phase: 'waiting' | 'preparing' | 'ready' | 'failed';
	open: boolean;
	mods: number;
	missing: string[];
	guests: HostGuest[];
	error: string | null;
	handed: boolean;
};

export type InviteView = {
	name: string;
	minecraft: string;
	loader: string | null;
	mods: number;
	size: number;
	missing: string[];
};

type EntryView = { rowId: string; address: string };

class WorldHosting {
	view = $state.raw<HostView | null>(null);
	shown = $state(false);
	copied = $state(false);
	hidden = $state(false);
	auto = $state(readAuto());
	error = $state<string | null>(null);
	busy = $state(false);
	#rowId = '';
	#timer: ReturnType<typeof setTimeout> | undefined;

	get knocking(): HostGuest | null {
		return this.view?.guests.find((g) => g.place === 'knocking') ?? null;
	}

	take(view: HostView | null) {
		this.view = view;
	}

	async open(rowId: string) {
		this.#rowId = rowId;
		this.shown = true;
		await this.start();
	}

	async start() {
		if (this.busy) return;
		this.busy = true;
		this.error = null;
		this.hidden = false;
		this.copied = false;
		try {
			this.view = await invoke<HostView>('world_call_start', { rowId: this.#rowId });
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.busy = false;
		}
	}

	pickAuto(on: boolean) {
		this.auto = on;
		try {
			if (on) localStorage.removeItem(AUTO_KEY);
			else localStorage.setItem(AUTO_KEY, 'off');
		} catch {
			void 0;
		}
	}

	tellAuto() {
		const texts = { knock: t('worldCall.knock.notice', { nick: '{nick}' }), copied: t('worldCall.auto.copied'), failed: t('worldCall.auto.failed') };
		if (!WORLD_CALL || !isTauriAvailable()) return;
		void invoke('world_call_auto', { on: this.auto, texts }).catch(() => undefined);
	}

	pickHidden(on: boolean) {
		this.hidden = on;
		this.copied = false;
	}

	async copy() {
		await this.#try(async () => {
			await navigator.clipboard.writeText(await invoke<string>('world_call_invite', { private: this.hidden }));
			this.copied = true;
			clearTimeout(this.#timer);
			this.#timer = setTimeout(() => (this.copied = false), 4000);
		});
	}

	async answer(guest: HostGuest, yes: boolean) {
		await this.#try(() => invoke('world_call_answer', { id: guest.id, yes }));
	}

	async remove(guest: HostGuest) {
		await this.#try(() => invoke('world_call_remove', { id: guest.id }));
	}

	async stop() {
		await this.#try(() => invoke('world_call_stop'));
		this.view = null;
		this.shown = false;
	}

	async #try(work: () => Promise<unknown>) {
		this.error = null;
		try {
			await work();
		} catch (e) {
			this.error = errorText(e);
		}
	}
}

class WorldVisit {
	step = $state<'closed' | 'ask' | 'direct' | 'knocking' | 'offer' | 'entering' | 'done'>('closed');
	link = $state('');
	invite = $state.raw<InviteView | null>(null);
	error = $state<string | null>(null);
	through = $state(false);
	#turn = 0;

	get buildName(): string {
		return t('worldCall.join.build', { name: this.invite?.name ?? '' });
	}

	ask() {
		this.link = '';
		this.error = null;
		this.step = 'ask';
	}

	async follow(link: string) {
		this.link = link;
		await this.knock();
	}

	async knock(agreed = false) {
		if (!agreed && /^(bmlauncher:\/*join\?code=)?d/i.test(this.link.trim())) {
			this.error = null;
			this.step = 'direct';
			return;
		}
		const turn = ++this.#turn;
		this.error = null;
		this.step = 'knocking';
		try {
			await library.refresh();
			if (turn !== this.#turn) return;
			const nick = library.account?.name;
			if (!nick) {
				this.step = 'ask';
				this.error = t('worldCall.join.noAccount');
				void navigateApp('/accounts');
				return;
			}
			const invite = await invoke<InviteView>('world_call_knock', { code: this.link.trim(), nick });
			if (turn !== this.#turn) return;
			this.invite = invite;
			this.step = 'offer';
		} catch (e) {
			if (turn !== this.#turn) return;
			this.error = errorText(e);
			this.step = 'ask';
		}
	}

	async enter() {
		const nick = library.account?.name;
		const invite = this.invite;
		if (!nick || !invite) return;
		if (shortcutLauncher.busy) {
			this.error = t('deepLink.play.busy');
			return;
		}
		const turn = ++this.#turn;
		this.error = null;
		this.through = !isLicensed(library.account);
		this.step = 'entering';
		try {
			const entry = await invoke<EntryView>('world_call_enter', { throughList: this.through, label: this.buildName });
			if (turn !== this.#turn) return;
			await library.refresh();
			logUi(`Мир друга: запускаю сборку ${entry.rowId}`);
			this.step = 'done';
			await shortcutLauncher.run(
				() =>
					invoke<LaunchVanillaOutcomeDto>('instances_launch_row', {
						rowId: entry.rowId,
						nick,
						server: this.through ? null : entry.address,
						serverName: invite.name
					}),
				invite.minecraft,
				invite.name,
				entry.rowId
			);
		} catch (e) {
			if (turn !== this.#turn) return;
			this.error = errorText(e);
			this.step = 'offer';
		}
	}

	close() {
		const leaving = this.step !== 'done';
		this.#turn++;
		this.step = 'closed';
		this.invite = null;
		this.link = '';
		if (leaving) void invoke('world_call_leave').catch(() => undefined);
	}
}

export const worldHosting = new WorldHosting();
export const worldVisit = new WorldVisit();

let started = false;

export function startWorldCalls() {
	if (started || !WORLD_CALL || !isTauriAvailable()) return;
	started = true;
	void import('@tauri-apps/api/event').then(({ listen }) => listen<HostView | null>('world-call-host', (e) => worldHosting.take(e.payload)));
	void invoke<HostView | null>('world_call_state')
		.then((v) => worldHosting.take(v))
		.catch(() => undefined);
}
