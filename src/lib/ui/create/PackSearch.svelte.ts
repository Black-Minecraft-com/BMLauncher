import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { catalogSource } from '#lib/ui/catalog/catalogSource.svelte.ts';
import { EMPTY_FILTERS, searchFilters, type Hit, type SearchPage } from '#lib/ui/catalog/types.ts';

const DEBOUNCE_MS = 300;
const MIN_CHARS = 2;

export class PackSearch {
	query = $state('');
	hits = $state<Hit[]>([]);
	busy = $state(false);
	open = $state(false);

	private turn = 0;
	private readonly projectType: string;
	private timer: ReturnType<typeof setTimeout> | null = null;

	constructor(projectType: string) {
		this.projectType = projectType;
	}

	input(value: string) {
		this.query = value;
		if (this.timer) clearTimeout(this.timer);
		const q = value.trim();
		if (q.length < MIN_CHARS) {
			this.turn++;
			this.hits = [];
			this.open = false;
			this.busy = false;
			return;
		}
		this.open = true;
		this.busy = true;
		this.timer = setTimeout(() => void this.run(q), DEBOUNCE_MS);
	}

	close() {
		this.open = false;
	}

	dispose() {
		if (this.timer) clearTimeout(this.timer);
		this.turn++;
	}

	private async run(q: string) {
		if (!isTauriAvailable()) return;
		const mine = ++this.turn;
		try {
			const page = await invoke<SearchPage>('content_search', {
				request: {
					query: q,
					projectType: this.projectType,
					source: catalogSource.value,
					rowId: null,
					matchInstance: false,
					page: 1,
					sort: 'relevance',
					...searchFilters(EMPTY_FILTERS)
				}
			});
			if (mine === this.turn) this.hits = page.hits.slice(0, 8);
		} catch {
			if (mine === this.turn) this.hits = [];
		} finally {
			if (mine === this.turn) this.busy = false;
		}
	}
}
