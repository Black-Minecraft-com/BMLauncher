<script lang="ts">
	import { body, MINI_HEIGHT, MINI_WIDTH, steps } from './miniPixel.ts';

	let { dot = 3 }: { dot?: number } = $props();
</script>

<svg class="mini" width={MINI_WIDTH * dot} height={MINI_HEIGHT * dot} viewBox="0 0 {MINI_WIDTH} {MINI_HEIGHT}" shape-rendering="crispEdges" aria-hidden="true">
	<g class="hop">
	<g>
		{#each body as d (`${d.x}:${d.y}`)}<rect class={d.ink} x={d.x} y={d.y} width="1.02" height="1.02" />{/each}
	</g>
	{#each steps as legs, i (i)}
		<g class="legs" style:animation-delay="{i * 110 - 440}ms">
			{#each legs as d (`${d.x}:${d.y}`)}<rect class={d.ink} x={d.x} y={d.y} width="1.02" height="1.02" />{/each}
		</g>
	{/each}
	</g>
</svg>

<style>
	.mini {
		--fur: #54455e;
		--fur-hi: #6b5977;
		--eye: #c3d66a;
		--pupil: #16121a;
		display: block;
		overflow: visible;
	}

	:global([data-theme='light']) .mini {
		--fur: #fbf4f7;
		--fur-hi: #ffffff;
		--pupil: #2a2226;
	}

	.L {
		fill: var(--ui-accent);
	}

	.F {
		fill: var(--fur);
	}

	.H {
		fill: var(--fur-hi);
	}

	.i {
		fill: color-mix(in srgb, var(--ui-accent) 55%, var(--fur));
	}

	.n {
		fill: color-mix(in srgb, var(--ui-accent) 80%, #fff);
	}

	.e {
		fill: var(--eye);
	}

	.p {
		fill: var(--pupil);
	}

	.hop {
		animation: hop 440ms steps(1) infinite;
	}

	.legs {
		opacity: 0;
		animation: step 440ms steps(1) infinite;
	}

	@keyframes hop {
		0% {
			transform: translateY(-1px);
		}
		25% {
			transform: none;
		}
	}

	@keyframes step {
		0% {
			opacity: 1;
		}
		25% {
			opacity: 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.hop,
		.legs {
			animation: none;
		}

		.legs:nth-of-type(2) {
			opacity: 1;
		}
	}
</style>
