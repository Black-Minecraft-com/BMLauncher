<script lang="ts">
	import { t as tr } from '#lib/i18n/index.svelte.ts';
	import { Search } from '@lucide/svelte';
	import ListLookToggle from '#lib/ui/ListLookToggle.svelte';
	import type { ListLook } from '#lib/ui/listLook.svelte.ts';
	import Pagination from '../Pagination.svelte';
	import { formatCount } from '../types.ts';
	import type { CatalogSearch } from './catalogSearch.svelte.ts';

	let { search, look }: { search: CatalogSearch; look: ListLook } = $props();

	const loading = $derived(search.loading);
	const result = $derived(search.result);
</script>

<div class="searchbar">
	<label class="search">
		<Search size={16} />
		<input
			class="search__input"
			type="search"
			placeholder={tr(search.source === 'curseforge' ? `catalog.searchCf.${search.type}` : `catalog.search.${search.type}`)}
			bind:value={search.query}
			oninput={() => search.typed()}
		/>
	</label>
	<span class="count" class:count--loading={loading}>
		{loading ? tr('catalog.searching') : tr('catalog.found', { count: formatCount(result.total) })}
	</span>
	<ListLookToggle {look} grouping={false} />
	{#if result.hits.length > 0}
		<div class="searchbar__pager">
			<Pagination top page={result.page} pages={result.pages} onpage={(p) => search.run(p)} />
		</div>
	{/if}
</div>

<style>
	.searchbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px 12px;
	}

	.searchbar__pager {
		display: flex;
		flex-shrink: 0;
		margin-left: auto;
		padding-left: 6px;
	}

	.searchbar__pager :global(.pager--top) {
		padding: 0;
	}

	.search {
		display: flex;
		flex: 1 1 280px;
		align-items: center;
		gap: 8px;
		padding: 0 12px;
		border-radius: 10px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
	}

	.search__input {
		flex: 1;
		min-width: 0;
		padding: 10px 0;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 14px;
	}

	.count {
		color: var(--ui-text-muted);
		font-size: 12px;
		white-space: nowrap;
	}

	.count--loading {
		color: var(--ui-accent);
	}
</style>
