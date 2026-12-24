<script lang="ts" generics="T">
	import type { Snippet } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { isListExpanded, setListExpanded } from './filterMemory.svelte';

	let {
		items,
		limit,
		memory,
		id,
		pinned = () => false,
		chip
	}: {
		items: readonly T[];
		limit: number;
		memory: string;
		id: (item: T) => string;
		pinned?: (item: T) => boolean;
		chip: Snippet<[T]>;
	} = $props();

	const collapsible = $derived(items.length > limit + 1);
	const expanded = $derived(collapsible && isListExpanded(memory));
	const shown = $derived(collapsible && !expanded ? items.filter((item, i) => i < limit || pinned(item)) : items);
	const hidden = $derived(items.length - shown.length);
</script>

<div class="list">
	{#each shown as item (id(item))}
		{@render chip(item)}
	{/each}
	{#if collapsible}
		<button type="button" class="more" aria-expanded={expanded} onclick={() => setListExpanded(memory, !expanded)}>
			{expanded ? t('filter.less') : hidden > 0 ? t('common.more', { n: hidden }) : t('filter.more')}
		</button>
	{/if}
</div>

<style>
	.list {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.more {
		display: inline-flex;
		align-items: center;
		height: 28px;
		padding: 0 8px;
		border: 0;
		background: transparent;
		color: var(--ui-text-muted);
		font: inherit;
		font-size: 13px;
		font-weight: 600;
		cursor: pointer;
		transition: color 0.12s ease;
	}

	.more:hover {
		color: var(--ui-text-strong);
	}
</style>
