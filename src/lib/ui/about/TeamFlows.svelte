<script lang="ts">
	import type { Flow } from './teamBoard.svelte.ts';

	let { flows, width, height }: { flows: Flow[]; width: number; height: number } = $props();
</script>

<svg class="orbit__lines" viewBox="0 0 {width} {height}" preserveAspectRatio="none" aria-hidden="true">
	<defs>
		{#each flows as f (f.key)}
			<linearGradient id="about-flow-{f.key}" gradientUnits="userSpaceOnUse" x1={f.x1} y1={f.y1} x2={f.x2} y2={f.y2}>
				<stop offset="0" stop-color="rgb(var(--flow-{f.kind}))" stop-opacity="0.15" />
				<stop offset="1" stop-color="rgb(var(--flow-{f.kind}))" stop-opacity="0.85" />
			</linearGradient>
		{/each}
	</defs>
	{#each flows as f (f.key)}
		<line class="orbit__line" x1={f.x1} y1={f.y1} x2={f.x2} y2={f.y2} stroke="url(#about-flow-{f.key})" vector-effect="non-scaling-stroke" />
	{/each}
</svg>
{#each flows as f (f.key)}
	{#each [0, 1, 2] as k (k)}
		<span
			class="spark spark--{f.kind}"
			style:left="{f.x1}px"
			style:top="{f.y1}px"
			style:--dx="{f.dx}px"
			style:--dy="{f.dy}px"
			style:--dur="{f.dur}s"
			style:animation-delay="{(-k * f.dur) / 3}s"
		></span>
	{/each}
	<span
		class="ping"
		style:left="{f.x2}px"
		style:top="{f.y2}px"
		style:--dx="{-f.dx}px"
		style:--dy="{-f.dy}px"
		style:--dur="{f.dur * 1.25}s"
	></span>
{/each}

<style>
	.orbit__lines {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		pointer-events: none;
	}

	.orbit__line {
		stroke-width: 2;
		stroke-linecap: round;
	}

	.spark,
	.ping {
		position: absolute;
		pointer-events: none;
	}

	.spark {
		width: 9px;
		height: 9px;
		margin: -4.5px 0 0 -4.5px;
		border-radius: 2px;
		background: rgb(var(--c));
		box-shadow: 0 0 10px 2px rgb(var(--c) / 0.7);
		animation: travel var(--dur) cubic-bezier(0.45, 0, 0.55, 1) infinite;
	}

	.spark--code {
		--c: var(--flow-code);
	}

	.spark--purr {
		--c: var(--flow-purr);
		border-radius: 50%;
		width: 10px;
		height: 10px;
		margin: -5px 0 0 -5px;
	}

	.spark--bugs {
		--c: var(--flow-bugs);
	}

	.ping {
		width: 4px;
		height: 4px;
		margin: -2px 0 0 -2px;
		border-radius: 50%;
		background: var(--ui-text-strong);
		box-shadow: 0 0 6px var(--ui-text-strong);
		opacity: 0.85;
		animation: travel var(--dur) linear infinite;
	}

	@keyframes travel {
		0% {
			transform: translate(0, 0);
			opacity: 0;
		}
		12% {
			opacity: 1;
		}
		88% {
			opacity: 1;
		}
		100% {
			transform: translate(var(--dx), var(--dy));
			opacity: 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.spark,
		.ping {
			display: none;
		}
	}
</style>
