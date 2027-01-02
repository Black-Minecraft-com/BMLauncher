import { tick } from 'svelte';
import { needsShaderMod } from '#lib/ui/shaderHelp.ts';
import { rowFits, type ProjectVersionBrief } from '../installWhere.ts';
import { restoreScroll } from '../sessionMemory.ts';
import type { Hit, InstallTarget } from '../types.ts';
import type { CatalogSearch } from './catalogSearch.svelte.ts';
import type { CatalogTarget } from './catalogTarget.svelte.ts';
import type { ProjectVersions } from './projectVersions.svelte.ts';
import type { ScreenOptions } from './types.ts';

export class ProjectViewer {
	hit = $state<Hit | null>(null);
	listScroll = 0;
	readonly versions = $derived.by(() => (this.hit ? this.#versions.known(this.hit.projectId) : null));
	readonly installed = $derived.by(() => !!this.hit && this.#target.installed.has(this.hit.projectId));
	readonly fits = $derived.by(() => !!this.#target.row && !!this.versions && rowFits(this.versions, this.#target.row, this.#search.type));
	readonly noFit = $derived.by(
		() => this.#options.pinned && !this.#search.isPack && !!this.hit && !!this.#target.row && !!this.versions && !this.fits && !this.installed
	);
	readonly shaderNeedsMod = $derived.by(
		() => this.#search.type === 'shader' && (this.fits || this.installed) && needsShaderMod([...new Set((this.versions ?? []).flatMap((v) => v.loaders))])
	);
	readonly installTarget = $derived.by((): InstallTarget | null => {
		const { target } = this.#target;
		const { type, isPack } = this.#search;
		return target && !isPack && type !== 'datapack' && !(type === 'mod' && !target.loader) ? { ...target, projectType: type } : null;
	});
	#options: ScreenOptions;
	#search: CatalogSearch;
	#target: CatalogTarget;
	#versions: ProjectVersions;

	constructor(options: ScreenOptions, search: CatalogSearch, target: CatalogTarget, versions: ProjectVersions) {
		this.#options = options;
		this.#search = search;
		this.#target = target;
		this.#versions = versions;
	}

	async open(hit: Hit) {
		const { scroller, isPack } = this.#search;
		this.listScroll = scroller?.scrollTop ?? 0;
		this.hit = hit;
		void this.pickRow(hit);
		if (this.#options.pinned && !isPack) void this.#versions.of(hit.projectId).catch(() => undefined);
		await tick();
		this.#search.scroller?.scrollTo({ top: 0 });
		if (document.documentElement.dataset.pad && this.hit?.projectId === hit.projectId) {
			this.#search.scroller?.querySelector<HTMLElement>('button.back')?.focus({ preventScroll: true });
		}
	}

	async close() {
		const id = this.hit?.projectId;
		this.hit = null;
		await restoreScroll(this.#search.scroller, this.listScroll);
		await tick();
		if (id && !this.hit && document.documentElement.dataset.pad) {
			this.#search.scroller?.querySelector<HTMLElement>(`[data-pad-project="${CSS.escape(id)}"]`)?.focus({ preventScroll: true });
		}
	}

	async pickRow(hit: Hit) {
		if (this.#search.isPack || this.#options.pinned) return;
		let versions: ProjectVersionBrief[];
		try {
			versions = await this.#versions.of(hit.projectId);
		} catch {
			return;
		}
		if (this.hit?.projectId !== hit.projectId) return;
		const { rows, everywhere } = this.#target;
		const has = everywhere.get(hit.projectId);
		const fitting = rows
			.filter((r) => rowFits(versions, r, this.#search.type))
			.sort((a, b) => Number(!!a.locked) - Number(!!b.locked) || (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0));
		const best = fitting.find((r) => r.rowId === this.#options.startRow) ?? fitting.find((r) => has?.has(r.rowId)) ?? fitting[0] ?? null;
		if (best) await this.#target.use(best.rowId);
		else this.#target.clear();
	}
}
