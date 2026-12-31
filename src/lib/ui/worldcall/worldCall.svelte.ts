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

export type WorldLine = { relay: boolean; ping: number };

export type HostGuest = { id: string; friend: string | null; nick: string; place: 'knocking' | 'here' | 'away'; line: WorldLine | null };

const LINE_EVERY_MS = 3000;

export function lineText(line: WorldLine): string {
	return t(line.relay ? 'worldCall.line.relay' : 'worldCall.line.direct', { ping: line.ping });
}

export type Gift = { file: string; size: number };

export type HostView = {
	rowId: string;
	label: string;
	phase: 'waiting' | 'preparing' | 'ready' | 'failed';
	open: boolean;
	mods: number;
	missing: string[];
	gifts: Gift[];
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
	gifts: Gift[];
	hasBuild: boolean;
	changes: { add: number; remove: number } | null;
};

type EntryView = { rowId: string; address: string; throughList: boolean; noInternet: boolean };

class WorldHosting {
	view = $state.raw<HostView | null>(null);
	shown = $state(false);
	copied = $state(false);
	codeOnly = $state(false);
	hidden = $state(false);
	auto = $state(readAuto());
	error = $state<string | null>(null);
	busy = $state(false);
	#rowId = '';
	#expecting = false;
	#timer: ReturnType<typeof setTimeout> | undefined;

	get knocking(): HostGuest | null {
		return this.view?.guests.find((g) => g.place === 'knocking') ?? null;
	}

	get opened(): boolean {
		return this.view?.phase === 'ready' && this.view.open;
	}

	take(view: HostView | null) {
		this.view = view;
		if (!view) this.#expecting = false;
		else if (this.#expecting && (this.opened || view.phase === 'failed')) this.unfold();
	}

	hide() {
		this.shown = false;
		this.#expecting = (!!this.view || this.busy) && !this.opened;
	}

	unfold() {
		this.#expecting = false;
		this.shown = true;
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

	async copy(codeOnly = false) {
		await this.#try(async () => {
			const link = await invoke<string>('world_call_invite', { private: this.hidden });
			await navigator.clipboard.writeText(codeOnly ? link.split('code=')[1] : link);
			this.codeOnly = codeOnly;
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
		this.#expecting = false;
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

const DIRECT_CODE = /^(bmlauncher:\/*join\?code=)?d/i;

class WorldVisit {
	step = $state<'closed' | 'ask' | 'direct' | 'knocking' | 'offer' | 'entering' | 'done'>('closed');
	link = $state('');
	invite = $state.raw<InviteView | null>(null);
	error = $state<string | null>(null);
	through = $state(false);
	newcomer = $state(false);
	inside = $state(false);
	line = $state.raw<WorldLine | null>(null);
	bond = $state<'none' | 'looking' | 'friend' | 'stranger'>('none');
	take = $state(true);
	#direct = false;
	#watching: ReturnType<typeof setInterval> | undefined;
	#turn = 0;

	get slow(): boolean {
		return this.#direct && !!this.line?.relay;
	}

	get giving(): boolean {
		return this.bond === 'friend' && this.take && !!this.invite?.gifts.length;
	}

	async befriend() {
		if (this.invite && !this.invite.gifts.length) {
			void invoke('world_call_befriend').catch(() => undefined);
			return;
		}
		if (!this.invite || this.bond === 'looking' || this.bond === 'friend') return;
		const turn = this.#turn;
		this.bond = 'looking';
		const name = await invoke<string | null>('world_call_befriend').catch(() => null);
		if (turn === this.#turn) this.bond = name ? 'friend' : 'stranger';
	}

	#watch() {
		clearInterval(this.#watching);
		this.inside = true;
		this.line = null;
		const look = async () => {
			const way = await invoke<{ line: WorldLine | null } | null>('world_call_way').catch(() => null);
			this.inside = !!way;
			this.line = way?.line ?? null;
			if (!way) clearInterval(this.#watching);
		};
		this.#watching = setInterval(() => void look(), LINE_EVERY_MS);
		void look();
	}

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

	async walkIn(link: string, trusted: boolean) {
		this.link = link;
		const turn = this.#turn;
		await this.knock(trusted);
		const known = turn + 1 === this.#turn && this.step === 'offer' && this.invite;
		if (known && known.hasBuild && !known.gifts.length) await this.enter();
	}

	async knock(agreed = false) {
		if (!agreed && DIRECT_CODE.test(this.link.trim())) {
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
			this.bond = 'none';
			this.take = true;
			this.step = 'offer';
			void this.befriend();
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
		const take = this.giving;
		const turn = ++this.#turn;
		this.error = null;
		const licensed = isLicensed(library.account);
		this.through = !licensed;
		this.newcomer = false;
		this.step = 'entering';
		try {
			const entry = await invoke<EntryView>('world_call_enter', { throughList: this.through, label: this.buildName, take });
			if (turn !== this.#turn) return;
			this.through = entry.throughList;
			this.newcomer = licensed && entry.noInternet;
			await library.refresh();
			logUi(`Мир друга: запускаю сборку ${entry.rowId}`);
			this.#direct = DIRECT_CODE.test(this.link.trim());
			this.#watch();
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
