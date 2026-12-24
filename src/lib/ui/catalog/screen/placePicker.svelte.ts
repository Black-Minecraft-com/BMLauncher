import { createHomeScreen } from '#lib/packages/home/index.ts';
import { showInstallFailure } from '#lib/ui/trouble/installFailure.ts';
import { library } from '#lib/ui/library.svelte.ts';
import { getCachedVersionCatalog, setCachedVersionCatalog } from '#lib/versionCatalogSession.ts';
import { newPlaces, rowFits, type NewPlace, type PlaceRow, type ProjectVersionBrief } from '../installWhere.ts';
import type { Hit } from '../types.ts';
import type { CatalogInstaller } from './catalogInstaller.svelte.ts';
import type { CatalogSearch } from './catalogSearch.svelte.ts';
import type { CatalogTarget } from './catalogTarget.svelte.ts';
import type { Problem } from './problem.svelte.ts';
import type { ProjectVersions } from './projectVersions.svelte.ts';
import type { ScreenOptions } from './types.ts';

export class PlacePicker {
	dialog = $state<{ hit: Hit; rows: PlaceRow[]; places: NewPlace[] } | null>(null);
	readonly matters = $derived.by(() => !this.#search.isPack && !this.#options.pinned);
	#screen = createHomeScreen();
	#options: ScreenOptions;
	#search: CatalogSearch;
	#target: CatalogTarget;
	#versions: ProjectVersions;
	#installer: CatalogInstaller;
	#problem: Problem;

	constructor(options: ScreenOptions, search: CatalogSearch, target: CatalogTarget, versions: ProjectVersions, installer: CatalogInstaller, problem: Problem) {
		this.#options = options;
		this.#search = search;
		this.#target = target;
		this.#versions = versions;
		this.#installer = installer;
		this.#problem = problem;
	}

	async ask(hit: Hit) {
		this.#problem.clear();
		try {
			const versions = await this.#versions.of(hit.projectId);
			const cached = getCachedVersionCatalog();
			const catalog = cached && cached.versions.length > 0 ? cached : await this.#screen.loadVersionCatalog(false);
			setCachedVersionCatalog(catalog);
			const { type } = this.#search;
			this.dialog = {
				hit,
				rows: this.#target.rows.filter((r) => rowFits(versions, r, type)),
				places: newPlaces(versions, catalog.versions, type)
			};
		} catch (e) {
			this.#problem.show(e);
		}
	}

	async install(hit: Hit) {
		if (!this.matters) return this.#installer.install(hit);
		let versions: ProjectVersionBrief[];
		try {
			versions = await this.#versions.of(hit.projectId);
		} catch {
			return this.#installer.install(hit);
		}
		const { row } = this.#target;
		if (row && !this.#installer.locked && rowFits(versions, row, this.#search.type)) return this.#installer.install(hit);
		await this.ask(hit);
	}

	async intoRow(id: string) {
		const hit = this.#close();
		if (!hit || this.#target.rows.find((r) => r.rowId === id)?.locked) return;
		if (id !== this.#target.rowId) await this.#target.use(id);
		if (this.#target.everywhere.get(hit.projectId)?.has(id)) return;
		await this.#installer.install(hit);
	}

	async intoNew(versionId: string) {
		const hit = this.#close();
		if (!hit) return;
		this.#installer.setBusy(hit, true);
		this.#problem.clear();
		try {
			await this.#screen.installVanillaVersion(versionId);
			await this.#target.reload();
			void library.refresh();
			const { rows } = this.#target;
			const row = rows.find((r) => r.kind === 'primary' && r.sourceVersionId === versionId) ?? rows.find((r) => r.sourceVersionId === versionId);
			this.#installer.setBusy(hit, false);
			if (!row) return;
			await this.#target.use(row.rowId);
			await this.#installer.install(hit);
		} catch (e) {
			this.#installer.setBusy(hit, false);
			showInstallFailure(e);
		}
	}

	#close(): Hit | undefined {
		const hit = this.dialog?.hit;
		this.dialog = null;
		return hit;
	}
}
