<script lang="ts">
	let { size = 14 }: { size?: number } = $props();

	const RING = [0, 1, 2, 5, 8, 7, 6, 3];
	const cube = $derived(Math.max(2, Math.floor((size - 2) / 3)));
	const side = $derived(cube * 3 + 2);
</script>

<svg class="runner" width={side} height={side} viewBox="0 0 {side} {side}" shape-rendering="crispEdges" aria-hidden="true">
	{#each RING as place, i (place)}
		<rect x={(place % 3) * (cube + 1)} y={Math.floor(place / 3) * (cube + 1)} width={cube} height={cube} style:animation-delay="{i * 110 - 880}ms" />
	{/each}
</svg>

<style>
	.runner {
		display: inline-block;
		flex-shrink: 0;
		vertical-align: -2px;
	}

	rect {
		fill: currentColor;
		opacity: 0.18;
		animation: step 880ms steps(1) infinite;
	}

	@keyframes step {
		0% {
			opacity: 1;
		}
		12.5% {
			opacity: 0.7;
		}
		25% {
			opacity: 0.4;
		}
		37.5% {
			opacity: 0.18;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		rect {
			opacity: 0.6;
			animation: none;
		}
	}
</style>
