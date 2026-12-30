<script lang="ts">
	import type { Snippet } from 'svelte';

	let { title, children }: { title?: string; children: Snippet } = $props();
</script>

<section class="block">
	{#if title}<h3 class="block__title">{title}</h3>{/if}
	{@render children()}
</section>

<style>
	.block {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.block__title {
		margin: 0;
		font-size: 17px;
	}
</style>
