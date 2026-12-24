import { t } from '#lib/i18n/index.svelte.ts';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { errorText, rawError } from '#lib/ui/home/describe.ts';

export type VaultStatus = {
	encrypted: boolean;
	portable: boolean;
	otherComputers: boolean;
	unreadable: boolean;
};

export type StorageInfo = {
	portable: boolean;
	portableBlocked: boolean;
	dataRoot: string;
	gamesRoot: string;
	isDefault: boolean;
	freeBytes: number | null;
	vault: VaultStatus;
	moving: boolean;
};

export type MovePlan = {
	target: string;
	needBytes: number;
	freeBytes: number | null;
	fast: boolean;
	reset: boolean;
};

export type MoveProgress = { phase: 'prepare' | 'copy' | 'cleanup' | 'done'; done: number; total: number };

export type StorageNotice = { kind: 'ok' | 'leftovers' | 'error'; text: string };

const ERROR_PREFIX = 'storage:';
const SPACE_RESERVE = 256 * 1024 * 1024;

function storageError(e: unknown): string {
	const raw = rawError(e);
	return raw.startsWith(ERROR_PREFIX) ? t(`storage.err.${raw.slice(ERROR_PREFIX.length)}`) : errorText(e);
}

export function formatBytes(n: number): string {
	if (n >= 1024 ** 3) return t('unit.gb', { v: (n / 1024 ** 3).toFixed(1) });
	if (n >= 1024 ** 2) return t('unit.mb', { v: Math.round(n / 1024 ** 2) });
	return t('unit.kb', { v: Math.max(1, Math.round(n / 1024)) });
}

class StorageController {
	info = $state<StorageInfo | null>(null);
	plan = $state<MovePlan | null>(null);
	progress = $state<MoveProgress | null>(null);
	notice = $state<StorageNotice | null>(null);
	checking = $state(false);
	moving = $state(false);
	cancelling = $state(false);
	private pendingTarget: string | null = null;

	readonly enoughSpace = $derived(
		!this.plan || this.plan.fast || this.plan.freeBytes === null || this.plan.freeBytes >= this.plan.needBytes + SPACE_RESERVE
	);
	readonly percent = $derived(
		this.progress && this.progress.total > 0 ? Math.min(100, Math.round((this.progress.done / this.progress.total) * 100)) : null
	);
	readonly locked = $derived(this.checking || this.moving);

	async load(): Promise<void> {
		if (!isTauriAvailable()) return;
		try {
			this.info = await invoke<StorageInfo>('storage_info');
		} catch (e) {
			this.notice = { kind: 'error', text: storageError(e) };
		}
	}

	async pickFolder(): Promise<void> {
		if (this.locked) return;
		this.notice = null;
		let picked: string | null;
		try {
			picked = await invoke<string | null>('storage_pick_folder');
		} catch (e) {
			this.notice = { kind: 'error', text: storageError(e) };
			return;
		}
		if (picked) await this.prepare(picked);
	}

	async prepareReset(): Promise<void> {
		if (this.locked) return;
		this.notice = null;
		await this.prepare(null);
	}

	private async prepare(target: string | null): Promise<void> {
		this.checking = true;
		this.plan = null;
		try {
			const plan = await invoke<Omit<MovePlan, 'reset'>>('storage_plan_move', { target });
			this.plan = { ...plan, reset: target === null };
			this.pendingTarget = target;
		} catch (e) {
			this.notice = { kind: 'error', text: storageError(e) };
		} finally {
			this.checking = false;
		}
	}

	dismissPlan(): void {
		if (this.moving) return;
		this.plan = null;
	}

	async confirm(): Promise<void> {
		if (!this.plan || this.moving || !this.enoughSpace) return;
		this.moving = true;
		this.cancelling = false;
		this.notice = null;
		this.progress = { phase: 'prepare', done: 0, total: this.plan.needBytes };
		const stop = await this.listen();
		try {
			const result = await invoke<{ info: StorageInfo; leftovers: boolean }>('storage_move', { target: this.pendingTarget });
			this.info = result.info;
			this.notice = result.leftovers
				? { kind: 'leftovers', text: t('storage.doneLeftovers') }
				: { kind: 'ok', text: this.plan?.reset ? t('storage.doneReset') : t('storage.done') };
			this.plan = null;
		} catch (e) {
			this.notice = { kind: 'error', text: storageError(e) };
		} finally {
			stop?.();
			this.progress = null;
			this.moving = false;
			this.cancelling = false;
			await this.load();
		}
	}

	async cancel(): Promise<void> {
		if (!this.moving || this.cancelling) return;
		this.cancelling = true;
		await invoke('storage_move_cancel').catch(() => {});
	}

	private async listen(): Promise<(() => void) | undefined> {
		try {
			const { listen } = await import('@tauri-apps/api/event');
			return await listen<MoveProgress>('storage-move-progress', (ev) => {
				if (this.moving) this.progress = ev.payload;
			});
		} catch {
			return undefined;
		}
	}
}

export const storage = new StorageController();
