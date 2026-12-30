import { t } from '#lib/i18n/index.svelte.ts';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { library } from '#lib/ui/library.svelte.ts';

export type LauncherKind = 'tlauncher' | 'legacylauncher' | 'official' | 'prism' | 'multimc' | 'curseforge' | 'modrinth' | 'atlauncher' | 'millida' | 'folder';

export type FoundInstance = {
	id: string;
	launcher: LauncherKind;
	name: string;
	gameVersion: string | null;
	loader: string | null;
	loaderVersion: string | null;
	versionGuessed: boolean;
	mods: number;
	worlds: number;
	path: string;
	imported: boolean;
	homes: string[];
	unsure: string[];
};

type ImportScan = { instances: FoundInstance[] };

type ImportOutcome = { id: string; name: string; rowId: string | null; error: string | null; planted: string[] };

export type ImportReport = { outcomes: ImportOutcome[]; cancelled: boolean };

type ImportProgress = { id: string; index: number; total: number; stage: 'loader' | 'copy'; done: number; size: number };

export const LAUNCHER_ORDER: LauncherKind[] = ['tlauncher', 'legacylauncher', 'official', 'prism', 'multimc', 'curseforge', 'modrinth', 'atlauncher', 'millida', 'folder'];

export class LauncherImport {
	found = $state<FoundInstance[]>([]);
	selected = $state(new Set<string>());
	places = $state<Record<string, string>>({});
	scanning = $state(false);
	scanned = $state(false);
	picking = $state(false);
	running = $state(false);
	cancelling = $state(false);
	progress = $state<ImportProgress | null>(null);
	report = $state<ImportReport | null>(null);
	error = $state<string | null>(null);

	private stopListen: (() => void) | null = null;

	get groups(): { launcher: LauncherKind; items: FoundInstance[] }[] {
		return LAUNCHER_ORDER.map((launcher) => ({ launcher, items: this.found.filter((f) => f.launcher === launcher) })).filter(
			(g) => g.items.length > 0
		);
	}

	get chosen(): FoundInstance[] {
		return this.found.filter((f) => this.selected.has(f.id));
	}

	get percent(): number | null {
		const p = this.progress;
		if (!p || p.stage !== 'copy' || p.size <= 0) return null;
		return Math.min(100, Math.round((p.done / p.size) * 100));
	}

	get current(): FoundInstance | null {
		const id = this.progress?.id;
		return id ? (this.found.find((f) => f.id === id) ?? null) : null;
	}

	get moved(): boolean {
		return !!this.report?.outcomes.some((o) => o.rowId);
	}

	get canSelectMore(): boolean {
		return this.found.some((f) => this.canImport(f) && !f.imported && !this.selected.has(f.id));
	}

	selectAll() {
		if (this.running) return;
		this.selected = new Set(this.found.filter((f) => this.selected.has(f.id) || (this.canImport(f) && !f.imported)).map((f) => f.id));
	}

	canImport(item: FoundInstance): boolean {
		return !!item.gameVersion || !!this.places[item.id];
	}

	place(item: FoundInstance, home: string) {
		if (this.running) return;
		this.places = { ...this.places, [item.id]: home };
		this.selected = new Set([...this.selected, item.id]);
	}

	toggle(item: FoundInstance) {
		if (this.running || !this.canImport(item)) return;
		const next = new Set(this.selected);
		if (next.has(item.id)) next.delete(item.id);
		else next.add(item.id);
		this.selected = next;
	}

	private merge(list: FoundInstance[], select: boolean) {
		const known = new Map(this.found.map((f) => [f.id, f]));
		for (const item of list) known.set(item.id, item);
		this.found = [...known.values()];
		if (!select) return;
		const next = new Set(this.selected);
		for (const item of list) if (this.canImport(item) && !item.imported) next.add(item.id);
		this.selected = next;
	}

	async scan() {
		if (this.scanning || !isTauriAvailable()) return;
		this.scanning = true;
		this.error = null;
		try {
			const res = await invoke<ImportScan>('import_scan');
			this.merge(res.instances, false);
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.scanning = false;
			this.scanned = true;
		}
	}

	async pickFolder() {
		if (this.picking || this.running) return;
		this.picking = true;
		this.error = null;
		try {
			const res = await invoke<ImportScan | null>('import_scan_folder', { title: t('import.pickTitle') });
			if (res) this.merge(res.instances, true);
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.picking = false;
		}
	}

	async run(): Promise<ImportReport | null> {
		const ids = this.chosen.map((f) => f.id);
		if (this.running || ids.length === 0) return null;
		this.running = true;
		this.cancelling = false;
		this.error = null;
		this.report = null;
		this.progress = null;
		await this.listen();
		try {
			const report = await invoke<ImportReport>('import_run', { ids, places: $state.snapshot(this.places) });
			this.report = report;
			const done = new Set(report.outcomes.filter((o) => o.rowId).map((o) => o.id));
			this.found = this.found.map((f) => (done.has(f.id) ? { ...f, imported: true } : f));
			this.selected = new Set([...this.selected].filter((id) => !done.has(id)));
			await library.refresh();
			return report;
		} catch (e) {
			this.error = errorText(e);
			return null;
		} finally {
			this.running = false;
			this.cancelling = false;
			this.progress = null;
			this.unlisten();
		}
	}

	async cancel() {
		if (!this.running || this.cancelling) return;
		this.cancelling = true;
		await invoke('import_cancel').catch(() => {});
	}

	private async listen() {
		this.unlisten();
		try {
			const { listen } = await import('@tauri-apps/api/event');
			this.stopListen = await listen<ImportProgress>('import-progress', (ev) => (this.progress = ev.payload));
		} catch {
			this.stopListen = null;
		}
	}

	private unlisten() {
		this.stopListen?.();
		this.stopListen = null;
	}
}

export async function importOfferCount(): Promise<number> {
	if (!isTauriAvailable()) return 0;
	return invoke<number>('import_offer').catch(() => 0);
}

export async function dismissImportOffer() {
	await invoke('import_offer_dismiss').catch(() => {});
}

export const launcherImport = new LauncherImport();
