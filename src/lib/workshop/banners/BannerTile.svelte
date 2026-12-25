<script lang="ts">
	import type { Target } from './command.ts';
	import type { Design } from './design.ts';
	import { paintFlat, type Cloths } from './pictures.ts';

	let { cloths, design, target = 'banner' }: { cloths: Cloths; design: Design; target?: Target } = $props();

	let canvas: HTMLCanvasElement;
	const cloth = $derived((target === 'shield' && cloths.shield) || cloths.banner);

	$effect(() => paintFlat(canvas, cloth, design, 1, cloth === cloths.banner ? 'banner' : 'shield'));
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
	canvas {
		display: block;
		width: 100%;
		image-rendering: pixelated;
	}
</style>
