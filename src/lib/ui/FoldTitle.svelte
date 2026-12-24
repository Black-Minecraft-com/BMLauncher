<script lang="ts">
	import { ChevronDown } from '@lucide/svelte';
	import { libraryFold } from '#lib/ui/library/libraryFold.svelte.ts';

	let { key, label, place }: { key: string; label: string; place: string } = $props();

	const folded = $derived(libraryFold.isFolded(key));
</script>

<button type="button" class="fold" aria-expanded={!folded} onclick={() => libraryFold.toggle(key, label, place)}>
	<span class="fold__chev" class:fold__chev--closed={folded} aria-hidden="true"><ChevronDown size={16} /></span>
	{label}
</button>

<style>
	.fold {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		margin-left: -6px;
		padding: 2px 8px 2px 4px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: inherit;
		font: inherit;
		cursor: pointer;
		transition: background-color 0.12s ease;
	}

	.fold:hover .fold__chev {
		color: var(--ui-text-strong);
	}

	.fold__chev {
		display: inline-flex;
		color: var(--ui-text-muted);
		transition: transform 0.15s ease;
	}

	.fold__chev--closed {
		transform: rotate(-90deg);
	}
</style>
