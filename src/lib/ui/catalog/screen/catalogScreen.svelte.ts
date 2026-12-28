import { tick, untrack } from 'svelte';
import { t as tr } from '#lib/i18n/index.svelte.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { displayName, splitVersionId } from '#lib/ui/home/describe.ts';
import { GameLauncher } from '#lib/ui/launch.svelte.ts';
import { library } from '#lib/ui/library.svelte.ts';
import { filtersKey, modsMemory } from '../catalogMemory.ts';
import { setCatalogSource, type CatalogSource } from '../catalogSource.svelte.ts';
import { categoryName, registerCategories } from '../labels.ts';
import { restoreScroll } from '../sessionMemory.ts';
import { TYPE_LOADERS, withPick, type FilterPick, type ProjectType } from '../types.ts';
import { CatalogInstaller } from './catalogInstaller.svelte.ts';
import { CatalogSearch } from './catalogSearch.svelte.ts';
import { CatalogTarget } from './catalogTarget.svelte.ts';
import { PlacePicker } from './placePicker.svelte.ts';
import { Problem } from './problem.svelte.ts';
import { ProjectVersions } from './projectVersions.svelte.ts';
import { ProjectViewer } from './projectViewer.svelte.ts';
import { sameView } from './sameView.ts';
import { START_TYPES, type ScreenOptions } from './types.ts';

export class CatalogScreenState {
	readonly options: ScreenOptions;
	readonly launcher = new GameLauncher(() => library.refresh());
	readonly problem = new Problem();
	readonly target = new CatalogTarget(this.problem);
	readonly search: CatalogSearch;
	readonly viewer: ProjectViewer;
	readonly installer: CatalogInstaller;
	readonly places: PlacePicker;
	readonly lockedLine = $derived.by(() => {
		const { target, row } = this.target;
		if (!this.options.pinned || !target || !row) return null;
		const loader = this.search.type === 'mod' && target.loader ? `${categoryName(target.loader)} ` : '';
		return tr('filter.forInstance', { name: displayName(row), what: `${loader}${target.gameVersion}` });
	});
	#scrollTop = 0;
	#seenSource: CatalogSource;

	constructor(options: ScreenOptions) {
		const versions = new ProjectVersions();
		this.options = options;
		this.search = new CatalogSearch(options, this.target, this.problem);
		this.viewer = new ProjectViewer(options, this.search, this.target, versions);
		this.installer = new CatalogInstaller(options, this.search, this.target, this.problem);
		this.places = new PlacePicker(options, this.search, this.target, versions, this.installer, this.problem);
		this.#seenSource = untrack(() => this.search.source);
	}

	async start() {
		const { startRow, pinned } = this.options;
		const { search, target, viewer } = this;
		const restored = startRow || pinned ? false : this.#restore();
		const savedKey = restored ? filtersKey(search.filters) : '';
		try {
			await target.reload();
		} catch {
			target.rows = [];
		}
		void target.loadEverywhere();
		if (restored) {
			if (filtersKey(search.filters) !== savedKey || search.result.hits.length === 0) await search.run(1);
			if (search.categories.length === 0) void search.loadCategories();
			if (search.gameVersions.length === 0) void search.loadGameVersions();
			if (viewer.hit) void viewer.pickRow(viewer.hit);
			return;
		}
		target.installed = new Map();
		if (startRow && target.rows.some((r) => r.rowId === startRow)) {
			await target.use(startRow);
			search.filters = search.baseFilters(true);
		}
		await Promise.all([search.loadCategories(), search.run(1), search.loadGameVersions()]);
	}

	stop() {
		this.search.stopTyping();
		this.#remember();
	}

	scrolled() {
		this.#scrollTop = this.search.scroller?.scrollTop ?? 0;
	}

	async pickType(next: ProjectType) {
		if (this.search.type === next) return;
		this.search.type = next;
		this.viewer.hit = null;
		await this.search.restart();
	}

	async openType(next: ProjectType) {
		if (!START_TYPES.includes(next)) return;
		this.viewer.hit = null;
		if (this.search.type === next) return;
		this.search.query = '';
		await this.pickType(next);
	}

	pickSource(next: CatalogSource) {
		if (this.search.source !== next) setCatalogSource(next);
	}

	followSource(next: CatalogSource) {
		if (next === this.#seenSource) return;
		this.#seenSource = next;
		this.viewer.hit = null;
		this.search.categories = [];
		void this.search.restart();
	}

	async pickFilter(kind: FilterPick, id: string) {
		const { search } = this;
		this.viewer.hit = null;
		search.setFilters(withPick(search.filters, kind, id, TYPE_LOADERS[search.type]));
		await tick();
		search.scroller?.scrollTo({ top: 0 });
	}

	async play() {
		const { row, instances } = this.target;
		if (!row) return;
		const nick = library.account?.name || row.nick?.trim() || null;
		if (!nick) return void navigateApp('/accounts');
		await this.launcher.run(() => instances.launchRow(row.rowId, nick), splitVersionId(row.sourceVersionId).game, displayName(row), row.rowId);
	}

	#remember() {
		if (this.options.pinned) return;
		const { search, target, viewer } = this;
		modsMemory.write({
			source: search.source,
			rowId: target.rowId,
			type: search.type,
			query: search.query,
			sort: search.sort,
			filters: search.filters,
			result: search.result,
			installed: target.installed,
			categories: search.categories,
			gameVersions: search.gameVersions,
			viewing: viewer.hit,
			listScroll: viewer.listScroll,
			scroll: this.#scrollTop
		});
	}

	#restore(): boolean {
		const { search, target, viewer } = this;
		const saved = modsMemory.read();
		const asked = this.options.startType;
		if (!saved || saved.source !== search.source || !sameView(saved.type, asked)) return false;
		search.type = saved.type;
		search.query = saved.query;
		search.sort = saved.sort;
		search.filters = saved.filters;
		search.result = saved.result;
		target.installed = saved.installed;
		search.categories = saved.categories;
		registerCategories(search.categories);
		search.gameVersions = saved.gameVersions;
		viewer.hit = asked ? null : saved.viewing;
		viewer.listScroll = saved.listScroll;
		this.#scrollTop = saved.scroll;
		void restoreScroll(search.scroller, saved.scroll);
		return true;
	}
}
