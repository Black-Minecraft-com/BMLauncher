<script lang="ts" module>
	import type { Shape } from './design.ts';

	const ART: Record<Shape, readonly string[]> = {
		small_ball: ['.........', '.........', '...a.a...', '..a.b.a..', '...b.b...', '..a.b.a..', '...a.a...', '.........', '.........'],
		large_ball: ['..a.a.a..', '.a.b.b.a.', 'a.b...b.a', '.b..a..b.', 'a..a.a..a', '.b..a..b.', 'a.b...b.a', '.a.b.b.a.', '..a.a.a..'],
		star: ['....a....', '....a....', '...aba...', 'aaaabaaaa', '.abbbbba.', '..abbba..', '..aabaa..', '.aa...aa.', '.a.....a.'],
		creeper: ['.........', '.aaa.aaa.', '.aba.aba.', '.aaa.aaa.', '....b....', '..aabaa..', '..abbba..', '..aa.aa..', '..a...a..'],
		burst: ['a...a...a', '.a..b..a.', '..b.a.b..', 'a..b.b..a', '.b..a..b.', '...b.b...', '....a....', '....b....', '....a....']
	};
</script>

<script lang="ts">
	import { tintCss } from './design.ts';

	let { shape, colors }: { shape: Shape; colors: readonly string[] } = $props();

	const dots = $derived(ART[shape].flatMap((row, y) => [...row].flatMap((c, x) => (c === '.' ? [] : [{ x, y, fill: tintCss(colors[(c === 'a' ? x + y : 1) % colors.length]) }]))));
</script>

<svg viewBox="0 0 9 9" shape-rendering="crispEdges" aria-hidden="true">
	{#each dots as { x, y, fill } (y * 9 + x)}<rect {x} {y} width="1" height="1" {fill} />{/each}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
	}
</style>
