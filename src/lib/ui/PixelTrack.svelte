<script lang="ts">
	import MiniPixel from './MiniPixel.svelte';
	import { miniWidth } from './miniPixel.ts';
	import { barLayout } from './pixelBar.ts';

	let { label, size = 10, dot = 3 }: { label: string; size?: number; dot?: number } = $props();

	const STEP_MS = 55;
	let width = $state(0);
	let dpr = $state(1);
	const layout = $derived(barLayout(width, size, dpr));
	const step = $derived(layout.cube + layout.gap);
	const under = $derived(Math.max(1, Math.ceil(miniWidth(dot) / step)));
	const hops = $derived(Math.max(0, layout.count - under));
</script>

<svelte:window bind:devicePixelRatio={dpr} />

<div class="track" bind:clientWidth={width} role="progressbar" aria-label={label} style:--cube="{layout.cube}px" style:--gap="{layout.gap}px">
	{#if hops}
		<div class="rider" style:--to="{hops * step}px" style:animation-duration="{hops * STEP_MS}ms" style:animation-timing-function="steps({hops})">
			<div class="cat" style:animation-duration="{hops * STEP_MS * 2}ms"><MiniPixel {dot} /></div>
			<div class="lit">{#each { length: under } as _, i (i)}<i></i>{/each}</div>
		</div>
	{/if}
	<div class="cells">{#each { length: layout.count } as _, i (i)}<i></i>{/each}</div>
</div>

<style>
	.track {
		position: relative;
		display: flex;
		flex-direction: column;
		justify-content: flex-end;
		min-width: 0;
	}

	.cells,
	.lit {
		display: flex;
		gap: var(--gap);
	}

	i {
		flex: none;
		width: var(--cube);
		height: var(--cube);
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	.rider {
		position: absolute;
		bottom: 0;
		left: 0;
		z-index: 1;
		animation: run linear infinite alternate;
	}

	.cat {
		width: max-content;
		animation: turn steps(1) infinite;
	}

	.lit i {
		background: var(--ui-accent);
		box-shadow: inset -2px -2px 0 color-mix(in srgb, var(--ui-accent) 72%, #2a0d1b);
	}

	@keyframes run {
		to {
			transform: translateX(var(--to));
		}
	}

	@keyframes turn {
		50% {
			transform: scaleX(-1);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.rider,
		.cat {
			animation: none;
		}
	}
</style>
