<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import UpdateNotice from '#lib/ui/UpdateNotice.svelte';
	import { splitVersionId } from '#lib/ui/home/describe.ts';
	import FilterPanel from './FilterPanel.svelte';
	import InstallWhereDialog from './InstallWhereDialog.svelte';
	import CatalogDialogs from './screen/CatalogDialogs.svelte';
	import CatalogHead from './screen/CatalogHead.svelte';
	import CatalogProject from './screen/CatalogProject.svelte';
	import CatalogResults from './screen/CatalogResults.svelte';
	import { CatalogScreenState } from './screen/catalogScreen.svelte.ts';
	import type { ProjectType } from './types.ts';

	let {
		startType = null,
		startRow = null,
		pinned = false,
		kinds = null,
		onclose
	}: {
		startType?: ProjectType | null;
		startRow?: string | null;
		pinned?: boolean;
		kinds?: readonly ProjectType[] | null;
		onclose?: (type: ProjectType) => void;
	} = $props();

	const screen = new CatalogScreenState({
		get startType() {
			return startType;
		},
		get startRow() {
			return startRow;
		},
		get pinned() {
			return pinned;
		}
	});
	const { search, target, viewer, places } = screen;

	$effect(() => {
		const next = search.source;
		untrack(() => screen.followSource(next));
	});

	let opened = false;
	$effect(() => {
		const asked = startType;
		if (opened && asked && !pinned) untrack(() => void screen.openType(asked));
		opened = true;
	});

	$effect(() => target.syncLocks());

	onMount(() => {
		void screen.start();
		return () => screen.stop();
	});
</script>

<div class="page">
	<CatalogHead {screen} {kinds} {onclose} />

	<UpdateNotice launcher={screen.launcher} />

	{#if places.dialog}
		<InstallWhereDialog
			title={places.dialog.hit.title}
			rows={places.dialog.rows}
			places={places.dialog.places}
			currentRowId={target.rowId || null}
			preferGame={target.row ? splitVersionId(target.row.sourceVersionId).game : null}
			onrow={(id) => void places.intoRow(id)}
			onnew={(id) => void places.intoNew(id)}
			onclose={() => (places.dialog = null)}
		/>
	{/if}

	<div class="body">
		<div class="results" bind:this={search.scroller} onscroll={() => screen.scrolled()}>
			{#if viewer.hit}
				{@const hit = viewer.hit}
				{#key hit.projectId}
					<CatalogProject {screen} {hit} {onclose} />
				{/key}
			{:else}
				<CatalogResults {screen} />
			{/if}
		</div>

		{#if !viewer.hit}
			<FilterPanel
				type={search.type}
				categories={search.categories}
				gameVersions={search.gameVersions}
				filters={search.filters}
				sort={search.sort}
				onfilters={(next) => search.setFilters(next)}
				onsort={(next) => search.setSort(next)}
				curseforge={search.source === 'curseforge'}
				locked={screen.lockedLine}
			/>
		{/if}
	</div>
</div>

<CatalogDialogs {screen} />

<style>
	.page {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 14px;
		min-height: 0;
	}

	.body {
		display: flex;
		flex: 1;
		gap: 18px;
		min-height: 0;
	}

	.results {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
		overflow-y: auto;
		scrollbar-width: none;
		padding-right: 4px;
	}
</style>
