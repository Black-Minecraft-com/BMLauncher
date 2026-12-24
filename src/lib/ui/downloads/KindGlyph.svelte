<script lang="ts">
	import { glyph } from './glyphs.ts';
	import type { JobKind } from './types.ts';

	let { kind, bad = false }: { kind: JobKind | 'note'; bad?: boolean } = $props();
</script>

<span class="glyph" class:glyph--bad={bad} aria-hidden="true">
	<svg width="24" height="24" viewBox="0 0 8 8" shape-rendering="crispEdges">
		{#each glyph(kind) as d (`${d.x}:${d.y}`)}<rect class:soft={d.soft} x={d.x} y={d.y} width="1" height="1" />{/each}
	</svg>
</span>

<style>
	.glyph {
		display: grid;
		place-items: center;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		border: 2px solid var(--ui-ink);
		border-radius: 9px;
		background: var(--ui-accent);
	}

	.glyph rect {
		fill: var(--ui-on-accent);
	}

	.glyph .soft {
		opacity: 0.5;
	}

	.glyph--bad {
		background: var(--ui-danger);
	}

	.glyph--bad rect {
		fill: #fff;
	}
</style>
