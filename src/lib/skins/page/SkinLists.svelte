<script lang="ts">
	import { tick, untrack } from 'svelte';
	import CosmeticsBar from '../cosmetics/CosmeticsBar.svelte';
	import CosmeticsPanel from '../cosmetics/CosmeticsPanel.svelte';
	import PseudoPanel from '../pseudo/PseudoPanel.svelte';
	import { skinUi } from '../skinUi.svelte.ts';
	import { small } from '../small.ts';
	import CapesTab from './CapesTab.svelte';
	import SkinTabs from './SkinTabs.svelte';
	import type { SkinsPage } from './skinsPage.svelte.ts';
	import SkinsTab from './SkinsTab.svelte';

	let { page, onbrowse }: { page: SkinsPage; onbrowse: () => void } = $props();

	const tab = $derived(skinUi.tab);
	let listsEl = $state<HTMLElement | null>(null);
	let toplineEl = $state<HTMLElement | null>(null);
	let toplineH = $state(56);

	function onListScroll() {
		const top = listsEl?.scrollTop ?? 0;
		skinUi.scroll[skinUi.shelf] = top;
		if (top > 12) skinUi.stuck = true;
		else if (top < 2) skinUi.stuck = false;
	}

	$effect(() => {
		const el = toplineEl;
		if (!el) return;
		const watch = new ResizeObserver(() => (toplineH = el.offsetHeight));
		watch.observe(el);
		return () => watch.disconnect();
	});

	let filterSeen = `${skinUi.query}|${skinUi.onlyNew}`;

	$effect(() => {
		const now = `${skinUi.query}|${skinUi.onlyNew}`;
		if (now === filterSeen) return;
		filterSeen = now;
		if (listsEl) listsEl.scrollTop = 0;
	});

	$effect(() => {
		void skinUi.shelf;
		const el = listsEl;
		if (!el) return;
		const key = skinUi.shelf;
		untrack(() => {
			el.scrollTop = skinUi.scroll[key] ?? 0;
			void tick().then(() => requestAnimationFrame(() => (el.scrollTop = skinUi.scroll[key] ?? 0)));
		});
	});
</script>

<div class="lists" bind:this={listsEl} style:--topline-h="{toplineH}px" onscroll={onListScroll}>
	<div class="topline" class:topline--stuck={skinUi.stuck} bind:this={toplineEl}>
		<SkinTabs />
		{#if tab === 'cosmetics' && !small.current}<CosmeticsBar />{/if}
	</div>
	{#if tab === 'cosmetics' && small.current}<CosmeticsBar />{/if}
	{#if tab === 'cosmetics'}
		<CosmeticsPanel url={page.stageUrl} variant={page.stage.variant} />
	{:else if tab === 'pseudo'}
		<PseudoPanel {page} />
	{:else if tab === 'capes'}
		<CapesTab {page} />
	{:else}
		<SkinsTab {page} {onbrowse} />
	{/if}
</div>

<style>
	.lists {
		position: relative;
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 18px;
		min-width: 0;
		overflow-x: hidden;
		overflow-y: auto;
		overflow-anchor: none;
		padding-right: 4px;
	}

	.topline {
		position: sticky;
		top: 0;
		z-index: 4;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
		padding: 6px 0;
	}

	.topline::before {
		content: '';
		position: absolute;
		inset: 0 -14px 0 -14px;
		z-index: -1;
		border-radius: 0 0 var(--ui-radius-lg) var(--ui-radius-lg);
		background: color-mix(in srgb, var(--ui-bg) 72%, transparent);
		-webkit-backdrop-filter: blur(16px) saturate(1.3);
		backdrop-filter: blur(16px) saturate(1.3);
		box-shadow: 0 10px 24px -14px rgb(0 0 0 / 0.55);
		opacity: 0;
		pointer-events: none;
		transition: opacity 0.2s ease;
	}

	.topline--stuck::before {
		opacity: 1;
	}
</style>
