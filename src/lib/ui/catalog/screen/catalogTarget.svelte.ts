import { invoke } from '#lib/packages/core-bridge/index.ts';
import { InstancesFacade, type InstanceListRowDto } from '#lib/packages/instances/index.ts';
import { library } from '#lib/ui/library.svelte.ts';
import type { InstalledProject } from '../types.ts';
import type { Problem } from './problem.svelte.ts';
import type { Target } from './types.ts';

export class CatalogTarget {
	readonly instances = new InstancesFacade();
	rows = $state<InstanceListRowDto[]>([]);
	rowId = $state('');
	target = $state<Target | null>(null);
	installed = $state<ReadonlyMap<string, InstalledProject>>(new Map());
	everywhere = $state<ReadonlyMap<string, ReadonlySet<string>>>(new Map());
	readonly row = $derived(this.rows.find((r) => r.rowId === this.rowId) ?? null);
	#problem: Problem;

	constructor(problem: Problem) {
		this.#problem = problem;
	}

	async reload() {
		this.rows = [...(await this.instances.loadLibrary()).rows];
	}

	syncLocks() {
		const fresh = new Map(library.rows.map((r) => [r.rowId, !!r.locked]));
		const stale = this.rows.some((r) => fresh.has(r.rowId) && !!r.locked !== fresh.get(r.rowId));
		if (stale) this.rows = this.rows.map((r) => (fresh.has(r.rowId) ? { ...r, locked: fresh.get(r.rowId) } : r));
	}

	clear() {
		this.rowId = '';
		this.target = null;
		this.installed = new Map();
	}

	async use(next: string) {
		if (next !== this.rowId) this.installed = new Map();
		this.rowId = next;
		await this.#load();
	}

	forgetInstalled(projectId: string) {
		const next = new Map(this.installed);
		next.delete(projectId);
		this.installed = next;
	}

	async refreshInstalled() {
		const id = this.rowId;
		if (!id) return;
		try {
			const list = await invoke<InstalledProject[]>('content_installed_details', { rowId: id });
			if (id === this.rowId) this.installed = new Map(list.map((p) => [p.projectId, p]));
			const next = new Map<string, ReadonlySet<string>>();
			for (const [projectId, set] of this.everywhere) {
				const copy = new Set(set);
				copy.delete(id);
				if (copy.size) next.set(projectId, copy);
			}
			for (const item of list) next.set(item.projectId, new Set([...(next.get(item.projectId) ?? []), id]));
			this.everywhere = next;
		} catch {
			return;
		}
	}

	async loadEverywhere() {
		const lists = await Promise.all(
			this.rows.map((r) =>
				invoke<InstalledProject[]>('content_installed_details', { rowId: r.rowId })
					.then((list) => list.map((item) => [item.projectId, r.rowId] as const))
					.catch(() => [])
			)
		);
		const next = new Map<string, Set<string>>();
		for (const [projectId, id] of lists.flat()) next.set(projectId, (next.get(projectId) ?? new Set()).add(id));
		this.everywhere = next;
	}

	async #load() {
		if (!this.rowId) return this.clear();
		try {
			this.target = await invoke<Target>('content_target', { rowId: this.rowId });
		} catch (e) {
			this.#problem.show(e);
			return;
		}
		await this.refreshInstalled();
	}
}
