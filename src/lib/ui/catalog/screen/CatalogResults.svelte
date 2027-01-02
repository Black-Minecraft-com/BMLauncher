<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import ProxyNotice from '#lib/ui/ProxyNotice.svelte';
	import { listLook, type ListLook } from '#lib/ui/listLook.svelte.ts';
	import ActiveFilters from '../ActiveFilters.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import CatalogEmpty from '../CatalogEmpty.svelte';
	import ListSkeleton from '../ListSkeleton.svelte';
	import Pagination from '../Pagination.svelte';
	import ProjectCard from '../ProjectCard.svelte';
	import type { ProjectType } from '../types.ts';
	import CatalogHint from './CatalogHint.svelte';
	import CatalogSearchBar from './CatalogSearchBar.svelte';
	import type { CatalogScreenState } from './catalogScreen.svelte.ts';
	import { START_TYPES } from './types.ts';

	let { screen }: { screen: CatalogScreenState } = $props();

	const TILE_TYPES: ReadonlySet<ProjectType> = new Set(['resourcepack', 'shader']);
	const looks = Object.fromEntries(START_TYPES.map((x) => [x, listLook(`catalog-${x}`, TILE_TYPES.has(x) ? 'tiles' : 'rows')])) as Record<ProjectType, ListLook>;

	const search = $derived(screen.search);
	const type = $derived(search.type);
	const result = $derived(search.result);
	const loading = $derived(search.loading);
	const error = $derived(screen.problem.text);
	const tiles = $derived(looks[type].view === 'tiles');
</script>

<CatalogSearchBar {search} look={looks[type]} />

<ActiveFilters filters={search.filters} onfilters={(next) => search.setFilters(next)} locked={screen.options.pinned && !!screen.target.target} lockLoaders={type === 'mod'} />

<CatalogHint {screen} />

<ProxyNotice />

{#if error}
	<div class="ui-error" role="alert">{error}<ProxyFix text={error} onretry={() => search.retry()} /></div>
{/if}

{#if loading && result.hits.length === 0}
	<ListSkeleton tile={tiles} count={tiles ? 8 : 6} />
{:else if result.hits.length === 0}
	{#if !error}
		<CatalogEmpty query={search.query} filtered={!search.pristine} onclearquery={() => search.clearQuery()} onreset={() => search.resetFilters()} />
	{/if}
{:else}
	{#if search.guess}
		<PixelSays>{t('catalog.pixel.layout', { typed: search.guess.typed.trim(), meant: search.guess.meant })}</PixelSays>
	{/if}
	{#key `${type}-${result.page}-${result.total}`}
		<div data-pad-results class:grid={tiles} class:list={!tiles} class:list--dim={loading}>
			{#each result.hits as hit, i (`${hit.projectId}:${i}`)}
				<ProjectCard
					{hit}
					index={i}
					tile={tiles}
					state={screen.installer.listState(hit)}
					onview={() => screen.viewer.open(hit)}
					onfilter={(kind, id) => screen.pickFilter(kind, id)}
					oninstall={type === 'modpack' ? () => void screen.installer.install(hit) : undefined}
					onbusy={type === 'modpack' ? () => screen.installer.openArriving(hit) : undefined}
				/>
			{/each}
		</div>
	{/key}
	<Pagination page={result.page} pages={result.pages} onpage={(p) => search.run(p)} />
{/if}

<style>
	.list {
		display: flex;
		flex-direction: column;
		gap: 10px;
		transition: opacity 0.15s ease;
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
		gap: 12px;
		transition: opacity 0.15s ease;
	}

	.list--dim {
		opacity: 0.55;
	}
</style>
