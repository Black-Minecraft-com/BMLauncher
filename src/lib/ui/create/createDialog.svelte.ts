import { t } from '#lib/i18n/index.svelte.ts';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import type { Hit } from '#lib/ui/catalog/types.ts';
import { downloads } from '#lib/ui/downloads/downloads.svelte.ts';
import { library } from '#lib/ui/library.svelte.ts';
import { playAfterInstall } from '#lib/ui/afterInstall.ts';
import { showInstallFailure } from '#lib/ui/trouble/installFailure.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { displayName } from '#lib/ui/home/describe.ts';
import type { CreateHost } from './CreateInstanceFlow.svelte.ts';

type Created = (rowId: string) => void;

export class CreateDialog {
	isOpen = $state(false);
	packHit = $state<Hit | null>(null);
	importOpen = $state(false);
	packBusy = $state(false);

	private listeners = new Set<Created>();

	readonly host: CreateHost = {
		installedIds: () => this.installedIds(),
		refresh: () => this.refresh(),
		created: (rowId, quick) => this.created(rowId, quick)
	};

	show() {
		this.isOpen = true;
	}

	close() {
		this.isOpen = false;
	}

	private created(rowId: string, quick: boolean) {
		if (quick || this.listeners.size > 0) this.showRow(rowId);
		void playAfterInstall(rowId);
	}

	private showRow(rowId: string) {
		if (this.listeners.size > 0) {
			this.listeners.forEach((fn) => fn(rowId));
			return;
		}
		const row = library.rows.find((r) => r.rowId === rowId);
		const label = row ? displayName(row) : rowId;
		void navigateApp(`/instances/browse?row=${encodeURIComponent(rowId)}&label=${encodeURIComponent(label)}`);
	}

	onCreated(fn: Created): () => void {
		this.listeners.add(fn);
		return () => this.listeners.delete(fn);
	}

	pickPack(hit: Hit) {
		this.isOpen = false;
		this.packHit = hit;
	}

	browsePacks() {
		this.isOpen = false;
		void navigateApp('/mods?type=modpack');
	}

	openImport() {
		this.isOpen = false;
		this.importOpen = true;
	}

	installedIds(): Set<string> {
		return new Set(library.rows.filter((r) => r.kind === 'primary').map((r) => r.sourceVersionId));
	}

	async refresh() {
		try {
			await library.refreshInstances();
		} catch {
			void 0;
		}
	}

	async installPackFile() {
		this.isOpen = false;
		if (this.packBusy) return;
		const path = await invoke<string | null>('instance_pick_file', { title: t('modpack.pickFileTitle') }).catch(() => null);
		if (path) await this.#installPack(path);
	}

	async #installPack(path: string) {
		if (this.packBusy) return;
		this.packBusy = true;
		downloads.show(true);
		try {
			const done = await invoke<{ rowId: string }>('modpack_install_file', { path, name: null });
			await this.refresh();
			void playAfterInstall(done.rowId);
		} catch (e) {
			showInstallFailure(e, () => void this.#installPack(path));
		} finally {
			this.packBusy = false;
		}
	}
}

export const createDialog = new CreateDialog();
