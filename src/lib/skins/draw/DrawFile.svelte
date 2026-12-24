<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { drawing } from './drawing.svelte.ts';
	import { SIDE } from './layout.ts';

	let canvas: HTMLCanvasElement;

	$effect(() => {
		void drawing.version;
		const pen = canvas.getContext('2d')!;
		pen.clearRect(0, 0, SIDE, SIDE);
		pen.drawImage(drawing.live.canvas, 0, 0);
	});
</script>

<button
	type="button"
	class="file"
	class:file--on={drawing.flat}
	aria-pressed={drawing.flat}
	aria-label={t(drawing.flat ? 'draw.toFigure' : 'draw.toFlat')}
	use:tip={{ text: t(drawing.flat ? 'draw.toFigure' : 'draw.toFlat'), side: 'top' }}
	onclick={() => (drawing.flat = !drawing.flat)}
>
	<canvas bind:this={canvas} width={SIDE} height={SIDE}></canvas>
</button>

<style>
	.file {
		padding: 10px;
		border: 0;
		border-radius: 12px;
		background-color: var(--ui-surface);
		background-image: conic-gradient(rgb(127 127 127 / 0.12) 25%, transparent 0 50%, rgb(127 127 127 / 0.12) 0 75%, transparent 0);
		background-size: 16px 16px;
		box-shadow: var(--ui-glass);
		cursor: pointer;
	}

	.file:hover,
	.file--on {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	canvas {
		display: block;
		width: 100%;
		aspect-ratio: 1;
		image-rendering: pixelated;
	}
</style>
