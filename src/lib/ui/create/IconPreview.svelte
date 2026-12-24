<script lang="ts">
	import { Boxes } from '@lucide/svelte';
	import type { IconManifest } from './iconManifest.ts';

	let {
		manifest,
		background,
		symbol,
		uploaded = null,
		size
	}: {
		manifest: IconManifest;
		background: string | null;
		symbol: string | null;
		uploaded?: string | null;
		size: number;
	} = $props();

	const bg = $derived(background ? manifest.gradient(background) : undefined);
	const url = $derived(symbol ? manifest.symbolUrl(symbol) : '');
</script>

<span class="icon" style:width="{size}px" style:height="{size}px" style:border-radius="{Math.round(size * 0.22)}px" style:background={uploaded ? 'none' : bg} aria-hidden="true">
	{#if uploaded}
		<img class="icon__img icon__img--full" src={uploaded} alt="" />
	{:else if url}
		<img class="icon__img" src={url} alt="" />
	{:else}
		<span class="icon__none"><Boxes size={Math.round(size * 0.46)} strokeWidth={1.5} /></span>
	{/if}
</span>

<style>
	.icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		overflow: hidden;
		background-color: var(--ui-field);
	}

	.icon__img {
		width: 78%;
		height: 78%;
		object-fit: contain;
		image-rendering: auto;
	}

	.icon__none {
		display: grid;
		place-items: center;
		color: var(--ui-text-muted);
	}

	.icon__img--full {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}
</style>
