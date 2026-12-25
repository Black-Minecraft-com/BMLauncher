<script lang="ts">
	import { drawLine, type Face } from './glyphs.ts';
	import type { Chunk, Style } from './ink.ts';

	let { face, learned, chunks, styles, scale = 2 }: { face: Face; learned: number; chunks: readonly Chunk[]; styles: readonly Style[]; scale?: number } = $props();

	let canvas = $state<HTMLCanvasElement>();
	const wide = $derived((void learned, chunks.reduce((sum, c) => sum + face.wide(c.text, styles.includes('bold')), 0)) + 4);

	$effect(() => {
		if (!canvas) return;
		void learned;
		const size = scale * Math.max(1, Math.ceil(devicePixelRatio));
		canvas.width = Math.ceil(wide * size);
		canvas.height = 14 * size;
		drawLine(canvas.getContext('2d')!, face, chunks, styles, { x: 2, y: 3, scale: size, shadow: true });
	});
</script>

<canvas bind:this={canvas} style:width="{wide * scale}px" aria-hidden="true"></canvas>

<style>
	canvas {
		display: block;
		max-width: 100%;
	}
</style>
