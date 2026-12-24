<script lang="ts">
	import type { Snippet } from 'svelte';
	import PixelSays from './PixelSays.svelte';

	let { title, children }: { title: string; children: Snippet } = $props();
</script>

<section class="soon">
	<h1 class="soon__title">{title}</h1>
	<PixelSays>{@render children()}</PixelSays>
</section>

<style>
	.soon {
		display: flex;
		flex-direction: column;
		gap: 16px;
		max-width: 560px;
	}

	.soon__title {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 20px;
		font-weight: 600;
	}
</style>
