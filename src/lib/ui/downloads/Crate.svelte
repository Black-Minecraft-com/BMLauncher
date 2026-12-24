<script lang="ts">
	import { cubes, type Mark, type Mood } from './crate.ts';

	let { mood, fill, mark }: { mood: Mood; fill: number | null; mark: Mark } = $props();

	const EYES = [2, 6];
	const part = $derived(mood === 'work' ? Math.max(fill ?? 0, 0.05) : mood === 'wait' ? (fill ?? 0) : mood === 'done' ? 1 : 0);
</script>

<span class="crate" class:crate--quiet={mood === 'sleep'} aria-hidden="true">
	<svg width="20" height="20" viewBox="0 0 10 10" shape-rendering="crispEdges">
		<path class="wood" d="M0 0h1v1h1v1h6V1h1V0h1v10H0z" />
		<path class="wood-light" d="M0 0h1v1H0zM9 0h1v1H9zM1 2h8v1H1z" />
		<path class="wood-dark" d="M0 9h10v1H0zM0 6h1v1H0zM9 5h1v1H9z" />
		<rect class="hole" x="1" y="3" width="8" height="6" />
		{#each cubes(part) as c (`${c.x}:${c.y}`)}
			<rect class="cube cube--{c.shade}" x={1 + c.x} y={3 + c.y} width="1" height="1" />
		{/each}
		{#each EYES as x (x)}
			{#if mood === 'sleep'}
				<rect class="lid" {x} y="6" width="2" height="1" />
			{:else if mood === 'done'}
				<path class="pupil" d="M{x === 2 ? 2 : 7} 5h1v1h-1zM{x === 2 ? 1 : 6} 6h1v1h-1zM{x === 2 ? 3 : 8} 6h1v1h-1z" />
			{:else if mood === 'failed'}
				<path class="bad" d="M{x === 2 ? 1 : 6} 4h1v1h1V4h1v1h-1v1h1v1h-1V6h-1v1h-1V6h1V5h-1z" />
			{:else}
				<rect class="eye" {x} y="4" width="2" height="3" />
				<rect class="pupil" x={x === 2 ? 3 : 6} y={mood === 'wait' ? 6 : 5} width="1" height="1" />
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

	.crate--quiet {
		opacity: 0.8;
	}

	.wood {
		fill: #a8703f;
	}

	.wood-light {
		fill: #cf9558;
	}

	.wood-dark {
		fill: #7a4c29;
	}

	.hole {
		fill: #26161f;
	}

	.cube--0 {
		fill: var(--ui-accent);
	}

	.cube--1 {
		fill: color-mix(in srgb, var(--ui-accent) 78%, #fff);
	}

	.cube--2 {
		fill: color-mix(in srgb, var(--ui-accent) 76%, #2a0d1b);
	}

	.lid {
		fill: #cdb9a4;
	}

	.eye {
		fill: #fff4e2;
	}

	.pupil {
		fill: #26161f;
	}

	.bad {
		fill: #ff6b6b;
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
