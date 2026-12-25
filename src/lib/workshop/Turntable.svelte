<script lang="ts" generics="S extends Stand">
	import { onMount } from 'svelte';
	import type { Stand } from './stand.ts';

	type Spot = (x: number, y: number) => void;
	let {
		label,
		make,
		onready,
		onhome,
		onpoke,
		onpoint,
		pointing = false
	}: { label: string; make: (canvas: HTMLCanvasElement, still: boolean) => S; onready: (stand: S) => void; onhome: () => void; onpoke?: Spot; onpoint?: Spot; pointing?: boolean } = $props();

	const SLIP = 5;

	let box: HTMLDivElement;
	let canvas: HTMLCanvasElement;
	let stand: S | null = null;
	let held = $state(false);
	let slipped = 0;

	onMount(() => {
		const watch = new ResizeObserver(() => stand?.resize(box.clientWidth, box.clientHeight));
		let wait = requestAnimationFrame(() => {
			wait = requestAnimationFrame(() => {
				const made = make(canvas, matchMedia('(prefers-reduced-motion: reduce)').matches);
				stand = made;
				watch.observe(box);
				onready(made);
			});
		});
		return () => {
			cancelAnimationFrame(wait);
			watch.disconnect();
			stand?.dispose();
		};
	});

	function grab(e: PointerEvent) {
		if (e.button !== 0) return;
		held = true;
		slipped = 0;
		canvas.setPointerCapture(e.pointerId);
	}

	function at(e: PointerEvent, tell: Spot | undefined) {
		if (!tell) return;
		const { left, top, width, height } = canvas.getBoundingClientRect();
		tell(((e.clientX - left) / width) * 2 - 1, 1 - ((e.clientY - top) / height) * 2);
	}

	function drag(e: PointerEvent) {
		if (!held) return at(e, onpoint);
		slipped += Math.abs(e.movementX) + Math.abs(e.movementY);
		stand?.turn(e.movementX, e.movementY);
	}

	function drop(e: PointerEvent) {
		if (held && slipped < SLIP) at(e, onpoke);
		held = false;
	}
</script>

<div class="box" role="img" aria-label={label} bind:this={box}>
	<canvas
		bind:this={canvas}
		class:pointing
		class:held
		onpointerdown={grab}
		onpointermove={drag}
		onpointerup={drop}
		onpointercancel={() => (held = false)}
		ondblclick={onhome}
		onwheel={(e) => {
			e.preventDefault();
			stand?.zoom(Math.sign(e.deltaY));
		}}
	></canvas>
</div>

<style>
	.box {
		position: absolute;
		inset: 0;
		overflow: hidden;
	}

	canvas {
		display: block;
		width: 100%;
		height: 100%;
		cursor: grab;
		touch-action: none;
	}

	.pointing {
		cursor: pointer;
	}

	.held {
		cursor: grabbing;
	}
</style>
