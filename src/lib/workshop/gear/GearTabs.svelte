<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import GearCharms from './GearCharms.svelte';
	import GearItems from './GearItems.svelte';
	import GearLook from './GearLook.svelte';
	import GearSets from './GearSets.svelte';
	import GearWords from './GearWords.svelte';
	import type { GearStudio } from './studio.svelte.ts';

	let { studio }: { studio: GearStudio } = $props();

	const VIEWS = { items: GearItems, charms: GearCharms, look: GearLook, words: GearWords, sets: GearSets };
	type Tab = keyof typeof VIEWS;

	let tab = $state<Tab>('items');
	let scroll = $state<HTMLDivElement | null>(null);

	const tabs = $derived((Object.keys(VIEWS) as Tab[]).map((id) => ({ id, label: t(`gear.tab.${id}`) })));
	const View = $derived(VIEWS[tab]);

	$effect(() => {
		void tab;
		void studio.slot;
		if (scroll) scroll.scrollTop = 0;
	});
</script>

<section class="shelf">
	<Segments items={tabs} value={tab} label={t('gear.tabs')} onpick={(next) => (tab = next)} />
	<div class="scroll" bind:this={scroll}><View {studio} /></div>
</section>

<style>
	.shelf {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.shelf > :global(.segments) {
		flex-wrap: wrap;
		flex-shrink: 0;
	}

	.shelf > :global(.segments > button) {
		flex: 1 0 auto;
		justify-content: center;
		padding-inline: 8px;
	}

	.scroll {
		flex: 1;
		min-height: 0;
		overflow: hidden auto;
		margin: 0 -6px;
		padding: 2px 6px;
	}

	@media (max-width: 1140px) {
		.shelf {
			padding: 10px;
		}
	}
</style>
