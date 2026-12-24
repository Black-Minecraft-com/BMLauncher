import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { i18n } from '#lib/i18n/index.svelte.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { logUi } from '#lib/ui/uiLog.ts';

export type UpdateInfo = {
	version: string;
	required: boolean;
	notes: string | null;
	changes: Record<string, string[]> | null;
	date: string | null;
	downloaded: boolean;
};

export type UpdateState = {
	current: string;
	checkedAt: number | null;
	checking: boolean;
	downloading: boolean;
	error: string | null;
	update: UpdateInfo | null;
	gamesRunning: number;
	autoCheck: boolean;
	watch: boolean;
	everyMin: number;
};

type Progress = { downloaded: number; total: number | null };

class LauncherUpdate {
	state = $state<UpdateState | null>(null);
	progress = $state<Progress | null>(null);
	installing = $state(false);
	actionError = $state<string | null>(null);
	later = $state(false);
	playAnyway = $state(false);
	quiet = $state(false);
	dismissed = $state<string | null>(null);
	#started = false;
	#born = Date.now();

	get popup(): 'required' | 'optional' | null {
		const u = this.state?.update;
		if (!u || (this.state?.gamesRunning ?? 0) > 0) return null;
		if (u.required) return this.playAnyway ? null : 'required';
		return this.later || this.quiet ? null : 'optional';
	}

	get toast(): boolean {
		const u = this.state?.update;
		return !!u && !this.popup && !this.installing && this.dismissed !== u.version;
	}

	#take(next: UpdateState | null) {
		const was = this.state?.update?.version;
		const now = next?.update?.version;
		if (now && now !== was && Date.now() - this.#born > 90_000) this.quiet = true;
		this.state = next;
	}

	get percent(): number | null {
		const p = this.progress;
		if (!p || !p.total) return null;
		return Math.min(100, Math.round((p.downloaded / p.total) * 100));
	}

	changes(info: UpdateInfo | null | undefined): string[] {
		const c = info?.changes;
		const pick = c?.[i18n.locale] ?? c?.en ?? c?.ru;
		if (pick?.length) return pick;
		return info?.notes ? [info.notes] : [];
	}

	async init() {
		if (this.#started || !isTauriAvailable()) return;
		this.#started = true;
		const { listen } = await import('@tauri-apps/api/event');
		await listen<UpdateState>('launcher-update-state', (e) => this.#take(e.payload));
		await listen<Progress>('launcher-update-progress', (e) => (this.progress = e.payload));
		this.state = await invoke<UpdateState>('launcher_update_state').catch(() => null);
	}

	async refresh() {
		if (!isTauriAvailable()) return;
		this.state = await invoke<UpdateState>('launcher_update_state').catch(() => this.state);
	}

	async check() {
		this.actionError = null;
		logUi('Обновление лаунчера: игрок нажал «Проверить»');
		this.state = await invoke<UpdateState>('launcher_update_check').catch(() => this.state);
	}

	async setAuto(on: boolean) {
		this.actionError = null;
		try {
			this.state = await invoke<UpdateState>('launcher_update_set_auto', { on });
		} catch (e) {
			this.actionError = errorText(e);
		}
	}

	async setWatch(on: boolean, everyMin: number) {
		this.actionError = null;
		try {
			this.state = await invoke<UpdateState>('launcher_update_set_watch', { on, everyMin });
		} catch (e) {
			this.actionError = errorText(e);
		}
	}

	dismiss() {
		const v = this.state?.update?.version ?? null;
		logUi(`Обновление лаунчера: игрок закрыл уведомление о ${v ?? '?'}`);
		this.dismissed = v;
	}

	async download() {
		this.actionError = null;
		try {
			await invoke('launcher_update_download');
		} catch (e) {
			this.actionError = errorText(e);
		}
	}

	async install() {
		if (this.installing) return;
		this.actionError = null;
		this.installing = true;
		logUi(`Обновление лаунчера: игрок нажал «Установить» (${this.state?.update?.version ?? '?'})`);
		try {
			await invoke('launcher_update_install');
		} catch (e) {
			this.actionError = errorText(e);
			this.installing = false;
		}
	}

	postpone() {
		logUi('Обновление лаунчера: игрок нажал «Позже»');
		this.later = true;
	}

	skipForNow() {
		logUi('Обновление лаунчера: обязательное не скачалось, игрок играет без него');
		this.playAnyway = true;
	}
}

export const launcherUpdate = new LauncherUpdate();
