import { invoke } from '#lib/packages/core-bridge/index.ts';
import { arrivals } from '#lib/ui/arriving/arrivals.svelte.ts';
import { invalidateContentUpdates } from '#lib/ui/instance/contentUpdates.svelte.ts';
import type { CardState, Hit } from '../types.ts';
import type { CatalogSearch } from './catalogSearch.svelte.ts';
import type { CatalogTarget } from './catalogTarget.svelte.ts';
import type { Problem } from './problem.svelte.ts';
import type { ScreenOptions } from './types.ts';

type DatapackPlan = { mode: 'mod' } | { mode: 'world'; worlds: string[] } | { mode: 'unavailable'; reason: string };

function mark(set: Set<string>, id: string, on: boolean): Set<string> {
	const copy = new Set(set);
	if (on) copy.add(id);
	else copy.delete(id);
	return copy;
}

export class CatalogInstaller {
	removing = $state<Hit | null>(null);
	packDialog = $state<Hit | null>(null);
	worldDialog = $state<{ hit: Hit; worlds: string[] } | null>(null);
	readonly locked = $derived.by(() => !this.#search.isPack && !!this.#target.row?.locked);
	#busy = $state(new Set<string>());
	#packsDone = $state(new Set<string>());
	#options: ScreenOptions;
	#search: CatalogSearch;
	#target: CatalogTarget;
	#problem: Problem;

	constructor(options: ScreenOptions, search: CatalogSearch, target: CatalogTarget, problem: Problem) {
		this.#options = options;
		this.#search = search;
		this.#target = target;
		this.#problem = problem;
	}

	setBusy(hit: Hit, on: boolean) {
		this.#busy = mark(this.#busy, hit.projectId, on);
	}

	cardState(hit: Hit): CardState {
		const shared = this.#sharedState(hit);
		if (shared) return shared;
		const entry = this.#target.installed.get(hit.projectId);
		if (!entry) return 'idle';
		return entry.matchesInstance ? 'installed' : 'other';
	}

	listState(hit: Hit): CardState {
		if (this.#options.pinned) return this.cardState(hit);
		return this.#sharedState(hit) ?? (this.#target.everywhere.has(hit.projectId) ? 'installed' : 'idle');
	}

	async install(hit: Hit, versionId: string | null = null) {
		if (this.#search.isPack) {
			this.#problem.clear();
			this.packDialog = hit;
			return;
		}
		if (this.locked) return;
		const { type } = this.#search;
		if (type === 'datapack' && !versionId) return this.#startDatapack(hit);
		if (!this.#target.rowId || this.#busy.has(hit.projectId)) return;
		await this.#work(hit, async () => {
			await invoke<string[]>('content_install', {
				rowId: this.#target.rowId,
				projectId: hit.projectId,
				projectType: type,
				versionId,
				title: hit.title
			});
			invalidateContentUpdates(this.#target.rowId);
			await this.#target.refreshInstalled();
		});
	}

	openArriving(hit: Hit) {
		const arrival = arrivals.of(hit.projectId);
		if (arrival) arrivals.open(arrival);
	}

	async remove(hit: Hit) {
		if (!this.#target.rowId || this.locked || this.#busy.has(hit.projectId)) return;
		await this.#work(hit, async () => {
			await invoke('content_remove', { rowId: this.#target.rowId, projectId: hit.projectId });
			this.#target.forgetInstalled(hit.projectId);
			invalidateContentUpdates(this.#target.rowId);
			await this.#target.refreshInstalled();
		});
	}

	async installToWorld(hit: Hit, world: string) {
		this.worldDialog = null;
		await this.#installDatapack(hit, world);
	}

	whenPackInstalled(hit: Hit): () => void {
		return () => void this.#packInstalled(hit);
	}

	async #packInstalled(hit: Hit) {
		this.#packsDone = mark(this.#packsDone, hit.projectId, true);
		try {
			await this.#target.reload();
		} catch {
			return;
		}
	}

	#sharedState(hit: Hit): CardState | null {
		if (this.#busy.has(hit.projectId)) return 'busy';
		if (this.#search.isPack && arrivals.of(hit.projectId)?.state === 'going') return 'busy';
		if (this.#search.isPack) return this.#packsDone.has(hit.projectId) ? 'ready' : 'idle';
		return null;
	}

	async #work(hit: Hit, job: () => Promise<void>) {
		this.setBusy(hit, true);
		this.#problem.clear();
		try {
			await job();
		} catch (e) {
			this.#problem.show(e);
		} finally {
			this.setBusy(hit, false);
		}
	}

	async #startDatapack(hit: Hit) {
		if (!this.#target.rowId || this.locked || this.#busy.has(hit.projectId)) return;
		let plan: DatapackPlan | null = null;
		await this.#work(hit, async () => {
			plan = await invoke<DatapackPlan>('datapack_plan', { rowId: this.#target.rowId, projectId: hit.projectId });
		});
		if (plan) await this.#follow(hit, plan);
	}

	async #follow(hit: Hit, plan: DatapackPlan) {
		if (plan.mode === 'mod') await this.#installDatapack(hit, null);
		else if (plan.mode === 'world') this.worldDialog = { hit, worlds: plan.worlds };
		else this.#problem.text = plan.reason;
	}

	async #installDatapack(hit: Hit, world: string | null) {
		await this.#work(hit, async () => {
			await invoke<string[]>('datapack_install', { rowId: this.#target.rowId, projectId: hit.projectId, world, title: hit.title });
			await this.#target.refreshInstalled();
		});
	}
}
