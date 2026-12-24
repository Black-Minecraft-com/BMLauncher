import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText, isCancelled } from '../home/describe';
import { ExportSelection } from './selection.svelte';
import type { ExportOutcome, ExportOverview, ExportSettings, ExportTarget, ServerFormat } from './types';

const DEFAULT_VERSION = '1.0.0';

export class PackExport {
	readonly rowId: string;
	overview = $state<ExportOverview | null>(null);
	selection = $state<ExportSelection | null>(null);
	loading = $state(true);
	running = $state(false);
	error = $state<string | null>(null);
	result = $state<ExportOutcome | null>(null);
	name = $state('');
	version = $state(DEFAULT_VERSION);
	target = $state<ExportTarget>('mrpack');
	serverFormat = $state<ServerFormat>('zip');
	includeIcon = $state(true);
	serverCore = $state(true);

	constructor(rowId: string) {
		this.rowId = rowId;
	}

	get modded(): boolean {
		return !!this.overview?.loader;
	}

	get canRun(): boolean {
		if (!this.overview || this.running || this.loading) return false;
		if (this.target === 'server') return this.modded;
		return !!this.selection && !this.selection.empty && this.name.trim().length > 0;
	}

	async load() {
		this.loading = true;
		this.error = null;
		try {
			const o = await invoke<ExportOverview>('pack_export_overview', { rowId: this.rowId });
			const saved = o.saved;
			this.overview = o;
			this.selection = new ExportSelection(o.tree, saved?.selected ?? null);
			this.name = saved?.name?.trim() || o.label;
			this.version = saved?.version?.trim() || DEFAULT_VERSION;
			this.target = saved?.target === 'server' && o.loader ? 'server' : 'mrpack';
			this.serverFormat = saved?.serverFormat ?? 'zip';
			this.includeIcon = saved?.includeIcon ?? true;
			this.serverCore = saved?.serverCore ?? true;
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.loading = false;
		}
	}

	settings(): ExportSettings {
		return {
			name: this.name.trim(),
			version: this.version.trim() || DEFAULT_VERSION,
			selected: this.selection?.paths() ?? null,
			target: this.target,
			serverFormat: this.serverFormat,
			includeIcon: this.includeIcon,
			serverCore: this.serverCore
		};
	}

	async run() {
		if (!this.canRun) return;
		this.running = true;
		this.error = null;
		this.result = null;
		try {
			this.result = await invoke<ExportOutcome>('pack_export_run', { rowId: this.rowId, settings: this.settings() });
		} catch (e) {
			if (!isCancelled(e)) this.error = errorText(e);
		} finally {
			this.running = false;
		}
	}

	reveal() {
		const path = this.result?.path;
		if (!path) return;
		invoke('pack_export_reveal', { path }).catch((e) => (this.error = errorText(e)));
	}

	again() {
		this.result = null;
		this.error = null;
	}
}
