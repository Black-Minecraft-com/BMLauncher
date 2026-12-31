<script lang="ts">
	import { t as tr } from '#lib/i18n/index.svelte.ts';
	import { ArrowLeft } from '@lucide/svelte';
	import { catalogSource, setCatalogSource } from '../catalogSource.svelte.ts';
	import SourceSwitch from '../SourceSwitch.svelte';
	import type { ProjectType } from '../types.ts';
	import { CATALOG_TABS } from './tabs.ts';
	import type { CatalogScreenState } from './catalogScreen.svelte.ts';

	let { screen, kinds, onclose }: { screen: CatalogScreenState; kinds: readonly ProjectType[] | null; onclose?: (type: ProjectType) => void } = $props();

	const type = $derived(screen.search.type);
	const pinned = $derived(screen.options.pinned);
	const shownTypes = $derived(kinds ? CATALOG_TABS.filter((x) => kinds.includes(x.id)) : CATALOG_TABS);
</script>

<header class="head">
	{#if pinned}
		<div class="way">
			<button type="button" class="back" onclick={() => onclose?.(type)}><ArrowLeft size={15} /> {tr('content.backToCollection')}</button>
			<SourceSwitch value={catalogSource.value} onpick={setCatalogSource} />
		</div>
	{:else}
		<SourceSwitch value={screen.search.source} onpick={(next) => screen.pickSource(next)} />
	{/if}
	<nav class="tabs" aria-label={tr('catalog.whatToSearch')}>
		{#each shownTypes as t (t.id)}
			<button type="button" class="tab" class:tab--active={type === t.id} onclick={() => screen.pickType(t.id)}>{tr(t.label)}</button>
		{/each}
	</nav>
</header>

<style>
	.head {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 14px;
	}

	.way {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 16px;
	}

	.back {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 7px 12px 7px 8px;
		border: 0;
		border-radius: 9px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 14px;
		cursor: pointer;
	}

	.back:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.tabs {
		display: flex;
		gap: 4px;
		margin-right: auto;
	}

	.tab {
		padding: 7px 14px;
		border: 0;
		border-radius: 9px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 14px;
		font-weight: 500;
		cursor: pointer;
		transition:
			color 0.15s ease,
			background-color 0.15s ease;
	}

	.tab:hover {
		color: var(--ui-text-strong);
	}

	.tab--active,
	.tab--active:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-weight: 700;
	}
</style>
