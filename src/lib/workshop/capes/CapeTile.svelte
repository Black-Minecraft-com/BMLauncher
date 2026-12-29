<script lang="ts">
	import { HIGH, WIDE, type Cape } from './design.ts';

	let { cape }: { cape: Cape } = $props();
</script>

<svg viewBox="0 0 {WIDE} {HIGH}" shape-rendering="crispEdges" aria-hidden="true">
	{#each cape as color, i (i)}<rect x={i % WIDE} y={Math.floor(i / WIDE)} width="1.02" height="1.02" fill={color} />{/each}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		border-radius: 6px;
	}
</style>
