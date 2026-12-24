<script lang="ts">
	import { onMount } from 'svelte';
	import { wardrobe } from '../cosmetics/wardrobe.svelte.ts';
	import { hsvToRgb } from './color.ts';
	import { drawing } from './drawing.svelte.ts';
	import { DrawPointer } from './pointer.svelte.ts';
	import { DrawScene } from './scene.ts';

	const { tools } = drawing;

	let box: HTMLDivElement;
	let canvas: HTMLCanvasElement;
	let scene = $state.raw<DrawScene | null>(null);
	let hovered = $state<number | null>(null);

	const pointer = new DrawPointer(drawing, {
		pick: (x, y) => (tools.tool === 'pipette' || tools.tool === 'recolor' ? scene?.pickSeen(x, y, (c) => drawing.opaque(c)) : scene?.pick(x, y)) ?? null,
		turn: (dx, dy) => {
			scene?.camera.turn(dx, dy);
			scene?.nudge();
		},
		slide: (dx, dy) => {
			scene?.camera.slide(dx, dy, box.clientHeight);
			scene?.nudge();
		},
		hover: (cell) => (hovered = cell),
		grab: (x, y) => {
			if (!scene?.grab(x, y)) return false;
			if (drawing.walk) drawing.frozen = true;
			return true;
		},
		bend: (x, y) => scene?.bend(x, y),
		straight: false
	});

	$effect(() => {
		void drawing.version;
		scene?.repaint();
	});

	$effect(() => scene?.show(drawing.variant, drawing.layer, drawing.parts));
	$effect(() => scene?.focus(drawing.focus));
	$effect(() => scene?.grid(tools.grid));
	$effect(() => scene?.walk(drawing.walk));
	$effect(() => scene?.freeze(drawing.frozen));
	$effect(() => void scene?.dress(drawing.dressed ? wardrobe.visible : {}));

	$effect(() => {
		if (!scene) return;
		const { own, twin } = hovered === null || tools.tool === 'turn' ? { own: [], twin: [] } : drawing.footprint(hovered);
		scene.mark(own, twin, tools.tool === 'brush' ? hsvToRgb(tools.color) : null);
	});

	export function home() {
		scene?.camera.home();
		scene?.relax();
		drawing.frozen = false;
	}

	onMount(() => {
		const made = new DrawScene(canvas, drawing.live.canvas);
		made.walk(drawing.walk);
		if (drawing.pose) made.pose = drawing.pose;
		scene = made;
		const watch = new ResizeObserver(() => made.resize(box.clientWidth, box.clientHeight));
		watch.observe(box);
		const wheel = (e: WheelEvent) => {
			e.preventDefault();
			made.wheel(e.deltaY, e.clientX, e.clientY);
		};
		canvas.addEventListener('wheel', wheel, { passive: false });
		return () => {
			watch.disconnect();
			canvas.removeEventListener('wheel', wheel);
			drawing.finish();
			scene = null;
			drawing.pose = made.pose;
			made.dispose();
		};
	});
</script>

<div class="scene" bind:this={box}>
	<canvas
		bind:this={canvas}
		class:drawing={pointer.over && (pointer.mode === 'idle' || pointer.mode === 'draw')}
		class:turning={pointer.mode !== 'idle' && pointer.mode !== 'draw'}
		onpointerdown={(e) => pointer.down(e)}
		onpointermove={(e) => pointer.move(e)}
		onpointerup={(e) => pointer.up(e)}
		onpointercancel={(e) => pointer.up(e)}
		onpointerleave={() => pointer.leave()}
		oncontextmenu={(e) => e.preventDefault()}
	></canvas>
</div>

<style>
	.scene {
		position: absolute;
		inset: 0;
	}

	canvas {
		display: block;
		width: 100%;
		height: 100%;
		cursor: grab;
		touch-action: none;
	}

	.drawing {
		cursor: crosshair;
	}

	.turning {
		cursor: grabbing;
	}
</style>
