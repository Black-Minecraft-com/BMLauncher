<script lang="ts">
	import { onMount } from 'svelte';
	import { css, hsvToRgb } from './color.ts';
	import { drawing } from './drawing.svelte.ts';
	import { SIDE, xOf, yOf } from './layout.ts';
	import { DrawPointer } from './pointer.svelte.ts';

	const { tools } = drawing;
	const MARGIN = 14;
	const FOOT = 62;
	const HEAD = 66;
	const BUTTONS = 68;
	const clamp = (x: number, min: number, max: number) => Math.max(min, Math.min(max, x));

	let box: HTMLDivElement;
	let canvas: HTMLCanvasElement;
	let hovered = $state<number | null>(null);
	let size = $state.raw({ w: 0, h: 0, dpr: 1 });
	let view = $state.raw({ zoom: 1, x: 0, y: 0 });

	const room = $derived(Math.max(64, Math.min(size.w - MARGIN - BUTTONS, size.h - HEAD - FOOT)));
	const centre = $derived(Math.min(size.w / 2, size.w - BUTTONS - room / 2));
	const middle = $derived((size.h - FOOT + HEAD) / 2);
	const cell = $derived((room / SIDE) * view.zoom);
	const left = $derived(centre + view.x - (cell * SIDE) / 2);
	const top = $derived(middle + view.y - (cell * SIDE) / 2);

	function pan(x: number, y: number, zoom = view.zoom) {
		const reach = (room * zoom) / 2;
		view = zoom <= 1 ? { zoom, x: 0, y: 0 } : { zoom, x: clamp(x, -reach, reach), y: clamp(y, -reach, reach) };
	}

	const slide = (dx: number, dy: number) => pan(view.x + dx, view.y + dy);

	const pointer = new DrawPointer(drawing, {
		pick: (cx, cy) => {
			const r = box.getBoundingClientRect();
			const x = Math.floor((cx - r.left - left) / cell);
			const y = Math.floor((cy - r.top - top) / cell);
			return x < 0 || y < 0 || x >= SIDE || y >= SIDE ? null : y * SIDE + x;
		},
		turn: slide,
		slide,
		hover: (c) => (hovered = c),
		straight: true
	});

	export function home() {
		view = { zoom: 1, x: 0, y: 0 };
	}

	function paint() {
		const pen = canvas.getContext('2d')!;
		const { w, h, dpr } = size;
		pen.setTransform(dpr, 0, 0, dpr, 0, 0);
		pen.clearRect(0, 0, w, h);
		pen.fillStyle = '#17181d';
		pen.fillRect(left, top, cell * SIDE, cell * SIDE);
		pen.fillStyle = '#24252d';
		for (let y = 0; y < SIDE; y += 2) for (let x = (y / 2) % 2 ? 2 : 0; x < SIDE; x += 4) pen.fillRect(left + x * cell, top + y * cell, cell * 2, cell * 2);
		pen.imageSmoothingEnabled = false;
		pen.drawImage(drawing.live.canvas, left, top, cell * SIDE, cell * SIDE);
		for (const r of drawing.layout.regions) {
			const x = left + r.u * cell;
			const y = top + r.v * cell;
			if (!drawing.parts.includes(r.part)) {
				pen.fillStyle = 'rgb(18 19 23 / 0.78)';
				pen.fillRect(x, y, r.w * cell, r.h * cell);
				continue;
			}
			if (tools.grid && cell > 4) {
				pen.beginPath();
				for (let i = 1; i < r.w; i++) {
					pen.moveTo(x + i * cell, y);
					pen.lineTo(x + i * cell, y + r.h * cell);
				}
				for (let i = 1; i < r.h; i++) {
					pen.moveTo(x, y + i * cell);
					pen.lineTo(x + r.w * cell, y + i * cell);
				}
				pen.lineWidth = 1;
				pen.strokeStyle = 'rgb(140 140 150 / 0.28)';
				pen.stroke();
			}
			pen.lineWidth = 1.5;
			pen.strokeStyle = r.layer === 'outer' ? 'rgb(200 240 81 / 0.55)' : 'rgb(255 255 255 / 0.5)';
			pen.strokeRect(x, y, r.w * cell, r.h * cell);
		}
		if (hovered === null) return;
		const { own, twin } = drawing.footprint(hovered);
		const brush = tools.tool === 'brush' ? css(hsvToRgb(tools.color)) : null;
		for (const [cells, dash] of [[twin, [3, 3]], [own, []]] as [number[], number[]][]) {
			for (const c of cells) {
				const x = left + xOf(c) * cell;
				const y = top + yOf(c) * cell;
				if (brush) {
					pen.fillStyle = brush;
					pen.fillRect(x, y, cell, cell);
				}
				pen.setLineDash([]);
				pen.lineWidth = 3;
				pen.strokeStyle = '#1a0b13';
				pen.strokeRect(x, y, cell, cell);
				pen.setLineDash(dash);
				pen.lineWidth = 1.5;
				pen.strokeStyle = '#fff';
				pen.strokeRect(x, y, cell, cell);
			}
		}
		pen.setLineDash([]);
	}

	$effect(() => {
		void drawing.version;
		if (size.w) paint();
	});

	onMount(() => {
		const resize = () => {
			const dpr = window.devicePixelRatio || 1;
			canvas.width = Math.round(box.clientWidth * dpr);
			canvas.height = Math.round(box.clientHeight * dpr);
			size = { w: box.clientWidth, h: box.clientHeight, dpr };
		};
		const watch = new ResizeObserver(resize);
		watch.observe(box);
		const wheel = (e: WheelEvent) => {
			e.preventDefault();
			const r = box.getBoundingClientRect();
			const zoom = clamp(view.zoom * Math.exp(-e.deltaY * 0.0014), 1, 8);
			const k = zoom / view.zoom;
			const px = e.clientX - r.left - centre;
			const py = e.clientY - r.top - middle;
			pan(px - (px - view.x) * k, py - (py - view.y) * k, zoom);
		};
		canvas.addEventListener('wheel', wheel, { passive: false });
		return () => {
			watch.disconnect();
			canvas.removeEventListener('wheel', wheel);
			drawing.finish();
		};
	});
</script>

<div class="flat" bind:this={box}>
	<canvas
		bind:this={canvas}
		class:drawing={pointer.over && pointer.mode !== 'turn' && pointer.mode !== 'slide'}
		class:turning={pointer.mode === 'turn' || pointer.mode === 'slide'}
		onpointerdown={(e) => pointer.down(e)}
		onpointermove={(e) => pointer.move(e)}
		onpointerup={(e) => pointer.up(e)}
		onpointercancel={(e) => pointer.up(e)}
		onpointerleave={() => pointer.leave()}
		oncontextmenu={(e) => e.preventDefault()}
	></canvas>
</div>

<style>
	.flat {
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
