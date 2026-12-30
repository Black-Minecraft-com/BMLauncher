import { onLatinKeys } from './keyboard.ts';
import { tick, untrack } from 'svelte';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { filtersKey } from '../catalogMemory.ts';
import { catalogSource } from '../catalogSource.svelte.ts';
import { registerCategories } from '../labels.ts';
import { EMPTY_FILTERS, searchFilters, type CatalogFilters, type CategoryTag, type GameVersionTag, type ProjectType, type SearchPage } from '../types.ts';
import type { CatalogTarget } from './catalogTarget.svelte.ts';
import type { Problem } from './problem.svelte.ts';
import { START_TYPES, type ScreenOptions } from './types.ts';

const TYPING_MS = 350;
const nothing = (): SearchPage => ({ hits: [], total: 0, page: 1, pages: 1 });

export class CatalogSearch {
	type = $state<ProjectType>('mod');
	query = $state('');
	sort = $state('downloads');
	filters = $state<CatalogFilters>(EMPTY_FILTERS);
	gameVersions = $state<GameVersionTag[]>([]);
	categories = $state<CategoryTag[]>([]);
	result = $state<SearchPage>(nothing());
	loading = $state(false);
	guess = $state<{ typed: string; meant: string } | null>(null);
	scroller = $state<HTMLElement | null>(null);
	readonly source = $derived(catalogSource.value);
	readonly isPack = $derived(this.type === 'modpack');
	readonly pristine = $derived.by(() => filtersKey(this.filters) === filtersKey(this.baseFilters()));
	#options: ScreenOptions;
	#target: CatalogTarget;
	#problem: Problem;
	#requestId = 0;
	#typing: ReturnType<typeof setTimeout> | undefined;

	constructor(options: ScreenOptions, target: CatalogTarget, problem: Problem) {
		this.#options = options;
		this.#target = target;
		this.#problem = problem;
		const start = untrack(() => options.startType);
		if (start && START_TYPES.includes(start)) this.type = start;
	}

	baseFilters(fit = this.#options.pinned): CatalogFilters {
		const clean = { ...EMPTY_FILTERS, exclusions: this.filters.exclusions };
		const { target } = this.#target;
		if (!fit || !target) return clean;
		const loader = this.type === 'mod' && target.loader && target.loader !== 'quilt' ? [target.loader] : [];
		return { ...clean, versions: new Set([target.gameVersion]), loaders: new Set(loader) };
	}

	async run(page = 1) {
		if (!isTauriAvailable()) return;
		const id = ++this.#requestId;
		this.loading = true;
		this.#problem.clear();
		try {
			const typed = this.query;
			let guess = page > 1 && this.guess?.typed === typed ? this.guess : null;
			let next = await this.#ask(guess?.meant ?? typed, page);
			const meant = page === 1 && next.hits.length === 0 ? onLatinKeys(typed) : null;
			if (meant && id === this.#requestId) {
				const other = await this.#ask(meant, 1);
				if (other.hits.length) [next, guess] = [other, { typed, meant }];
			}
			if (id !== this.#requestId) return;
			this.guess = guess;
			this.result = next;
			await tick();
			this.scroller?.scrollTo({ top: 0, behavior: page > 1 ? 'smooth' : 'auto' });
		} catch (e) {
			if (id === this.#requestId) this.#problem.show(e);
		} finally {
			if (id === this.#requestId) this.loading = false;
		}
	}

	#ask(query: string, page: number): Promise<SearchPage> {
		return invoke<SearchPage>('content_search', {
			request: {
				query,
				projectType: this.type,
				source: this.source,
				rowId: null,
				matchInstance: false,
				page,
				sort: this.sort,
				...searchFilters(this.filters)
			}
		});
	}

	typed() {
		clearTimeout(this.#typing);
		if (this.query.trim() && this.sort === 'downloads') this.sort = 'relevance';
		this.#typing = setTimeout(() => void this.run(1), TYPING_MS);
	}

	stopTyping() {
		clearTimeout(this.#typing);
	}

	clearQuery() {
		this.query = '';
		if (this.sort === 'relevance') this.sort = 'downloads';
		void this.run(1);
	}

	setFilters(next: CatalogFilters) {
		this.filters = this.#lock(next);
		void this.run(1);
	}

	resetFilters() {
		this.setFilters(this.baseFilters());
	}

	setSort(next: string) {
		this.sort = next;
		void this.run(1);
	}

	async restart() {
		this.filters = this.baseFilters();
		this.result = nothing();
		await Promise.all([this.loadCategories(), this.run(1)]);
	}

	retry() {
		if (!this.categories.length) void this.loadCategories();
		if (!this.gameVersions.length) void this.loadGameVersions();
		void this.run(1);
	}

	async loadCategories() {
		try {
			this.categories = await invoke<CategoryTag[]>('content_categories', { projectType: this.type, source: this.source });
			registerCategories(this.categories);
		} catch {
			this.categories = [];
		}
	}

	async loadGameVersions() {
		try {
			this.gameVersions = await invoke<GameVersionTag[]>('content_game_versions');
		} catch {
			this.gameVersions = [];
		}
	}

	#lock(next: CatalogFilters): CatalogFilters {
		if (!this.#options.pinned || !this.#target.target) return next;
		const base = this.baseFilters(true);
		if (this.type !== 'mod') return { ...next, versions: base.versions };
		return { ...next, versions: base.versions, loaders: base.loaders, excludeLoaders: new Set() };
	}
}
