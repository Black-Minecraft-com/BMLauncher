<script lang="ts">
	import { t as tr } from '#lib/i18n/index.svelte.ts';
	import { ArrowLeft } from '@lucide/svelte';
	import SourceSwitch from '../SourceSwitch.svelte';
	import type { ProjectType } from '../types.ts';
	import type { CatalogScreenState } from './catalogScreen.svelte.ts';

	let { screen, kinds, onclose }: { screen: CatalogScreenState; kinds: readonly ProjectType[] | null; onclose?: (type: ProjectType) => void } = $props();

	const TYPES: readonly { id: ProjectType; label: string }[] = [
		{ id: 'mod', label: 'nav.mods' },
		{ id: 'resourcepack', label: 'nav.resourcepacks' },
		{ id: 'shader', label: 'nav.shaders' },
		{ id: 'datapack', label: 'nav.datapacks' }
	];

	const type = $derived(screen.search.type);
	const pinned = $derived(screen.options.pinned);
	const shownTypes = $derived(kinds ? TYPES.filter((x) => kinds.includes(x.id)) : TYPES);
</script>

<header class="head">
	{#if pinned}
		<button type="button" class="back" onclick={() => onclose?.(type)}><ArrowLeft size={15} /> {tr('content.backToCollection')}</button>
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
