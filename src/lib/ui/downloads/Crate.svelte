<script lang="ts">
	import { cubes, type Mark, type Mood } from './crate.ts';

	let { mood, fill, mark }: { mood: Mood; fill: number | null; mark: Mark } = $props();

	const EYES = [2, 6];
	const part = $derived(mood === 'work' ? Math.max(fill ?? 0, 0.05) : mood === 'wait' ? (fill ?? 0) : 0);
</script>

<span class="crate" aria-hidden="true">
	<svg width="20" height="20" viewBox="0 0 10 10" shape-rendering="crispEdges">
		<path class="body" fill-rule="evenodd" d="M0 0h1v1h1v1h6V1h1V0h1v10H0zM1 3h8v6H1z" />
		{#each cubes(part) as c (`${c.x}:${c.y}`)}
			<rect class="cube cube--{c.shade}" x={1 + c.x} y={3 + c.y} width="1" height="1" />
		{/each}
		{#each EYES as x (x)}
			{#if mood === 'sleep'}
				<rect class="lid" {x} y="6" width="2" height="1" />
			{:else if mood === 'done'}
				<path class="eye" d="M{x === 2 ? 2 : 7} 5h1v1h-1zM{x === 2 ? 1 : 6} 6h1v1h-1zM{x === 2 ? 3 : 8} 6h1v1h-1z" />
			{:else if mood === 'failed'}
				<path class="bad" d="M{x === 2 ? 1 : 6} 4h1v1h1V4h1v1h-1v1h1v1h-1V6h-1v1h-1V6h1V5h-1z" />
			{:else}
				<path class="eye" fill-rule="evenodd" d="M{x} 4h2v3h-2zM{x === 2 ? 3 : 6} {mood === 'wait' ? 6 : 5}h1v1h-1z" />
			{/if}
		{/each}
	</svg>
	{#if mark}
		<svg class="mark" class:mark--bad={mark === 'failed'} width="12" height="12" viewBox="0 0 6 6" shape-rendering="crispEdges">
			{#if mark === 'failed'}
				<path d="M2 1h2v2H2zM2 4h2v1H2z" />
			{:else}
				<path d="M4 1h1v1H4v1H3v1H2V3H1V2h1v1h1V2h1z" />
			{/if}
		</svg>
	{/if}
</span>

<style>
	.crate {
		position: relative;
		display: block;
		width: 20px;
		height: 20px;
		flex-shrink: 0;
	}

	svg {
		display: block;
	}

	.body,
	.lid,
	.eye,
	.bad {
		fill: currentColor;
	}

	.cube {
		fill: currentColor;
		opacity: 0.3;
	}

	.cube--1 {
		opacity: 0.42;
	}

	.cube--2 {
		opacity: 0.22;
	}

	.mark {
		position: absolute;
		top: -5px;
		right: -6px;
		background: #3fae62;
		box-shadow: 0 0 0 1.5px var(--ui-ink);
	}

	.mark--bad {
		background: #d63a2c;
	}

	.mark path {
		fill: #fff;
	}
</style>
