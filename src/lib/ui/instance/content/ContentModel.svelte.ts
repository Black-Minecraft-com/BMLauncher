import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { contentUpdates, invalidateContentUpdates, type ContentKind, type ContentUpdates } from '../contentUpdates.svelte.ts';
import { ModDepGraph, ModDeps, type ModFile, type ModPlan } from '../modDeps.svelte.ts';
import { library } from '../../library.svelte';
import { ContentGroups } from './ContentGroups.svelte.ts';
import { ContentSelection } from './ContentSelection.svelte.ts';
import {
	ContentFilter,
	ContentRowBuilder,
	ContentSorter,
	type ContentRow,
	type ContentSortDir,
	type ContentSortKey,
	type RawContentFile
} from './contentRow.ts';

export class ContentModel {
	kind = $state<ContentKind>('mod');
	files = $state<RawContentFile[]>([]);
	loading = $state(true);
	error = $state<string | null>(null);
	busy = $state<ReadonlySet<string>>(new Set());
	plan = $state<ModPlan | null>(null);
	applying = $state(false);
	removing = $state<ContentRow | null>(null);
	removingMany = $state<ContentRow[] | null>(null);
	switching = $state<ContentRow | null>(null);
	grouped = $state(ContentModel.readGrouped());
	query = $state('');
	updatesOnly = $state(false);
	disabledOnly = $state(false);
	sortKey = $state<ContentSortKey>('name');
	sortDir = $state<ContentSortDir>('asc');

	readonly selection = new ContentSelection();
	readonly groups: ContentGroups;

	private readonly rowIdOf: () => string;
	private readonly deps: ModDeps;
	private asked = 0;

	constructor(rowId: () => string) {
		this.rowIdOf = rowId;
		this.deps = new ModDeps(rowId);
		this.groups = new ContentGroups(rowId);
	}

	get rowId(): string {
		return this.rowIdOf();
	}

	get updates(): ContentUpdates {
		return contentUpdates(this.rowId);
	}

	get rows(): ContentRow[] {
		const items = this.updates.report?.items ?? [];
		if (this.kind === 'datapack') return ContentRowBuilder.fromDatapacks(items);
		return ContentRowBuilder.fromFiles(this.kind, this.files, items);
	}

	get visible(): ContentRow[] {
		const list = ContentFilter.apply(this.rows, { updates: this.updatesOnly, disabled: this.disabledOnly, query: this.query });
		return ContentSorter.sort(list, this.sortKey, this.sortDir);
	}

	get enabledCount(): number {
		return this.rows.filter((r) => r.enabled).length;
	}

	get updateCount(): number {
		return this.rows.filter((r) => r.update).length;
	}

	get locked(): boolean {
		return !!library.rows.find((r) => r.rowId === this.rowId)?.locked;
	}

	get canToggle(): boolean {
		return this.kind === 'mod' || this.kind === 'resourcepack';
	}

	get selectedRows(): ContentRow[] {
		return this.rows.filter((r) => this.selection.has(r.key));
	}

	get sections() {
		return this.groups.book.sections(this.visible);
	}

	get canRemove(): boolean {
		return this.kind !== 'datapack' && !this.locked;
	}

	private get graph(): ModDepGraph {
		return new ModDepGraph(this.files as ModFile[], this.deps.links);
	}

	setGrouped(on: boolean) {
		this.grouped = on;
		try {
			localStorage.setItem('content-grouped', on ? '1' : '0');
		} catch {
			void 0;
		}
	}

	async enableSelected() {
		await this.setSelected(true);
	}

	async disableSelected() {
		await this.setSelected(false);
	}

	askRemoveSelected() {
		const rows = this.selectedRows.filter((r) => !r.frozen);
		if (rows.length > 0 && this.canRemove) this.removingMany = rows;
	}

	async confirmRemoveMany() {
		const rows = this.removingMany;
		this.removingMany = null;
		if (!rows) return;
		const files = rows.map((r) => r.file);
		await this.run(files, async () => {
			if (this.kind === 'mod') {
				const mods = (this.files as ModFile[]).filter((m) => files.includes(m.file));
				await this.deps.remove(mods);
				return;
			}
			for (const file of files) await invoke('instance_pack_remove', { rowId: this.rowId, kind: this.kind, file });
		});
		this.selection.clear();
	}

	async freeze(row: ContentRow, frozen: boolean) {
		try {
			await invoke('content_freeze_set', { rowId: this.rowId, path: row.path, frozen });
			await this.updates.check(true);
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async reveal(row: ContentRow) {
		try {
			await invoke('instances_browse_reveal', { rowId: this.rowId, relativePath: row.path });
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async copyLink(row: ContentRow) {
		if (!row.link) return;
		try {
			await navigator.clipboard.writeText(row.link);
		} catch {
			this.error = null;
		}
	}

	switched() {
		this.switching = null;
		invalidateContentUpdates(this.rowId);
		this.updates.revision += 1;
		void this.load();
	}

	groupSelected() {
		const paths = this.selectedRows.map((r) => r.path);
		if (paths.length === 0) return;
		this.groups.createFrom(paths);
		this.setGrouped(true);
		this.selection.clear();
	}

	moveSelected(groupId: string | null) {
		this.groups.move(this.selectedRows.map((r) => r.path), groupId);
		this.selection.clear();
	}

	setKind(kind: ContentKind) {
		if (kind === this.kind) return;
		this.selection.clear();
		this.kind = kind;
		this.query = '';
		this.updatesOnly = false;
		this.disabledOnly = false;
		this.files = [];
		void this.load();
	}

	setSort(key: ContentSortKey) {
		if (key === this.sortKey) return;
		this.sortKey = key;
		this.sortDir = key === 'name' ? 'asc' : 'desc';
	}

	async load() {
		const turn = ++this.asked;
		this.loading = true;
		try {
			const files = await this.fetchFiles();
			if (turn !== this.asked) return;
			this.files = files;
			this.error = null;
			if (this.kind === 'mod') await this.deps.load();
			this.afterLoad();
		} catch (e) {
			if (turn === this.asked) this.error = errorText(e);
		} finally {
			if (turn === this.asked) this.loading = false;
		}
	}

	toggle(row: ContentRow, enabled: boolean) {
		if (this.locked) return;
		if (this.kind === 'resourcepack') {
			void this.run([row.file], () => invoke('instance_pack_set_enabled', { rowId: this.rowId, file: row.file, enabled }));
			return;
		}
		const mod = this.modOf(row);
		if (!mod) return;
		if (enabled) {
			const all = [mod, ...this.graph.toEnableWith(mod)];
			void this.run(all.map((m) => m.file), () => this.deps.setEnabled(all, true));
			return;
		}
		const next = this.graph.planDisable(mod);
		if (next.orphans.length || next.dependents.length) this.plan = next;
		else void this.run([mod.file], () => this.deps.setEnabled([mod], false));
	}

	askRemove(row: ContentRow) {
		if (row.frozen) return;
		if (this.kind === 'mod') {
			const mod = this.modOf(row);
			if (mod) this.plan = this.graph.planRemove(mod);
			return;
		}
		this.removing = row;
	}

	async confirmRemovePack() {
		const row = this.removing;
		this.removing = null;
		if (!row) return;
		await this.run([row.file], () =>
			invoke('instance_pack_remove', { rowId: this.rowId, kind: this.kind, file: row.file })
		);
	}

	async confirmPlan(chosen: Set<string>) {
		const current = this.plan;
		if (!current || this.applying) return;
		this.applying = true;
		const extra = this.graph.settle(current, chosen);
		await this.run([current.target, ...extra].map((m) => m.file), () => this.deps.apply(current, extra));
		this.applying = false;
		this.plan = null;
	}

	switchedOn(row: ContentRow): boolean {
		return this.plan?.kind === 'disable' && this.plan.target.file === row.file ? false : row.enabled;
	}

	private afterLoad() {
		this.selection.retain(this.rows.map((r) => r.key));
		if (this.kind === 'datapack') return;
		const folder = ContentRowBuilder.folder(this.kind);
		this.groups.prune(new Set(this.rows.map((r) => r.path)), `${folder}/`);
	}

	private async setSelected(enabled: boolean) {
		const rows = this.selectedRows.filter((r) => r.enabled !== enabled);
		if (rows.length === 0 || !this.canToggle || this.locked) return;
		const files = rows.map((r) => r.file);
		await this.run(files, async () => {
			if (this.kind === 'mod') {
				const chosen = (this.files as ModFile[]).filter((m) => files.includes(m.file));
				const needed = enabled ? chosen.flatMap((m) => this.graph.toEnableWith(m)) : [];
				const mods = [...new Map([...chosen, ...needed].map((m) => [m.file, m])).values()];
				await this.deps.setEnabled(mods, enabled);
				return;
			}
			for (const file of files) await invoke('instance_pack_set_enabled', { rowId: this.rowId, file, enabled });
		});
	}

	private static readGrouped(): boolean {
		try {
			return localStorage.getItem('content-grouped') === '1';
		} catch {
			return false;
		}
	}

	private modOf(row: ContentRow): ModFile | null {
		return (this.files as ModFile[]).find((m) => m.file === row.file) ?? null;
	}

	private async fetchFiles(): Promise<RawContentFile[]> {
		if (this.kind === 'datapack') return [];
		if (this.kind === 'mod') return invoke<RawContentFile[]>('instance_mods', { rowId: this.rowId });
		return invoke<RawContentFile[]>('instance_pack_list', { rowId: this.rowId, kind: this.kind });
	}

	private async run(files: string[], task: () => Promise<unknown>) {
		this.busy = new Set([...this.busy, ...files]);
		this.error = null;
		try {
			await task();
		} catch (e) {
			this.error = errorText(e);
		} finally {
			invalidateContentUpdates(this.rowId);
			await this.load();
			const next = new Set(this.busy);
			for (const f of files) next.delete(f);
			this.busy = next;
		}
	}
}
