<script lang="ts">
	import { untrack } from 'svelte';
	import { fade } from 'svelte/transition';
	import { backdrop } from './backdrop.svelte.ts';

	const calm = typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;
	const duration = calm ? 0 : 700;
</script>

{#if backdrop.url}
	<div class="back" aria-hidden="true" transition:fade={{ duration }}>
		{#key backdrop.url}
			{@const shown = untrack(() => backdrop.file ?? '')}
			<div class="back__picture" class:back__picture--mirrored={backdrop.flipped.includes(shown)} style:background-image={`url("${backdrop.url}")`} transition:fade={{ duration }}></div>
		{/key}
		<div class="back__dim" style:opacity={backdrop.dim / 100}></div>
		<div class="back__veil"></div>
	</div>
{/if}

<style>
	.back,
	.back__picture,
	.back__dim,
	.back__veil {
		position: absolute;
		inset: 0;
	}

	.back {
		z-index: -1;
		overflow: hidden;
		pointer-events: none;
	}

	.back__picture {
		background-position: center;
		background-size: cover;
	}

	.back__picture--mirrored {
		transform: scaleX(-1);
	}

	.back__dim,
	.back__veil {
		background: var(--ui-rail);
	}

	.back__veil {
		opacity: 0.4;
	}
</style>
