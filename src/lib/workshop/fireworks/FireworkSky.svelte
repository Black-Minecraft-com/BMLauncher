<script lang="ts">
	import { isResting } from '#lib/ui/rest.ts';
	import { onMount } from 'svelte';
	import type { Firework } from './design.ts';
	import { Sky } from './sky.ts';

	let { firework, label }: { firework: Firework; label: string } = $props();

	const REST = 1.1;

	let box: HTMLButtonElement;
	let canvas: HTMLCanvasElement;
	let sky = $state.raw<Sky | null>(null);
	let idle = REST;

	export function launch(across = 0.5) {
		idle = 0;
		sky?.launch(firework, across);
	}

	$effect(() => {
		void firework;
		if (!sky) return;
		const timer = setTimeout(() => launch(0.4 + Math.random() * 0.2), 160);
		return () => clearTimeout(timer);
	});

	onMount(() => {
		const made = new Sky(canvas);
		const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
		const watch = new ResizeObserver(() => made.resize(box.clientWidth, box.clientHeight));
		watch.observe(box);
		made.resize(box.clientWidth, box.clientHeight);
		sky = made;
		let last = performance.now();
		let frame = requestAnimationFrame(function step(now) {
			frame = requestAnimationFrame(step);
			const seconds = Math.min(0.1, (now - last) / 1000);
			last = now;
			if (isResting()) return;
			if (made.quiet && !still) {
				idle += seconds;
				if (idle > REST) launch(0.35 + Math.random() * 0.3);
			}
			made.step(seconds);
		});
		return () => {
			cancelAnimationFrame(frame);
			watch.disconnect();
		};
	});

	function shoot(e: MouseEvent) {
		const { left, width } = box.getBoundingClientRect();
		launch(e.detail ? (e.clientX - left) / width : 0.5);
	}
</script>

<button type="button" class="sky" aria-label={label} bind:this={box} onclick={shoot}><canvas bind:this={canvas}></canvas></button>

<style>
	.sky {
		position: absolute;
		inset: 0;
		overflow: hidden;
		padding: 0;
		border: 0;
		background: #141a30;
		cursor: pointer;
	}

	canvas {
		position: absolute;
		bottom: 0;
		left: 0;
		image-rendering: pixelated;
	}
</style>
