<script lang="ts">
	import type { PixelArt } from './art.ts';

	let { art }: { art: PixelArt } = $props();

	const wide = $derived(Math.max(...art.rows.map((r) => r.length)));
	const dots = $derived(
		art.rows.flatMap((row, y) =>
			[...row.matchAll(/([a-z])\1*/g)].map((run) => ({ x: run.index, y, w: run[0].length, fill: art.colors[run[1]] }))
		)
	);
</script>

<svg viewBox="0 0 {wide} {art.rows.length}" shape-rendering="crispEdges" aria-hidden="true">
	{#each dots as { x, y, w, fill } (`${x}-${y}`)}<rect {x} {y} width={w} height="1" {fill} />{/each}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: 100%;
	}
</style>
