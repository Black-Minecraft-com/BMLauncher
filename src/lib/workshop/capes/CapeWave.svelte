<script lang="ts">
	import { isResting } from '#lib/ui/rest.ts';
	import { onMount } from 'svelte';
	import { HIGH, WIDE, type Cape } from './design.ts';

	let { capes, live = false, painting = false, width = 72 }: { capes: readonly Cape[]; live?: boolean; painting?: boolean; width?: number } = $props();

	const UNIT = 6;
	const ROOM = 1;
	const ACROSS = WIDE + ROOM * 2;
	const DOWN = HIGH + 1;
	const PAINT_MS = 3400;
	const SHOW_MS = 2600;
	const FRAME_MS = 32;

	let canvas = $state<HTMLCanvasElement>();
	let watched = $state(false);
	const still = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
	const moving = $derived(watched && !still && (live || painting));

	const inOrder = (step: number) => {
		const y = Math.floor(step / WIDE);
		const x = step % WIDE;
		return y * WIDE + (y % 2 ? WIDE - 1 - x : x);
	};

	function brush(ctx: CanvasRenderingContext2D, x: number, y: number, color: string) {
		const u = UNIT / 2;
		const dot = (dx: number, dy: number, fill: string) => {
			ctx.fillStyle = fill;
			ctx.fillRect(Math.round(x + dx * u), Math.round(y + dy * u), u, u);
		};
		dot(0, 0, color);
		dot(1, 0, color);
		dot(0, -1, color);
		dot(1, -1, color);
		dot(2, -1, '#c9ccd6');
		dot(1, -2, '#c9ccd6');
		dot(2, -2, '#8d91a0');
		for (let i = 3; i < 7; i++) {
			dot(i, -i, '#b9793f');
			dot(i, -i + 1, '#7d4d26');
		}
	}

	function draw(at: number, wave: number) {
		const ctx = canvas?.getContext('2d');
		if (!ctx || !capes.length) return;
		const turn = PAINT_MS + SHOW_MS;
		const cape = capes[painting ? Math.floor(at / turn) % capes.length : 0];
		const done = painting && moving ? Math.min(cape.length, Math.floor(((at % turn) / PAINT_MS) * cape.length)) : cape.length;
		const ready = new Set(Array.from({ length: done }, (_, i) => inOrder(i)));
		ctx.clearRect(0, 0, ctx.canvas.width, ctx.canvas.height);
		const shift = (y: number) => Math.round(Math.sin(at / 420 - y * 0.42) * wave * (y / (HIGH - 1)) * UNIT);
		for (let y = 0; y < HIGH; y++) {
			const left = ROOM * UNIT + shift(y);
			for (let x = 0; x < WIDE; x++) {
				ctx.fillStyle = ready.has(y * WIDE + x) ? cape[y * WIDE + x] : (x + y) % 2 ? 'rgb(255 255 255 / 0.05)' : 'rgb(255 255 255 / 0.09)';
				ctx.fillRect(left + x * UNIT, y * UNIT, UNIT, UNIT);
			}
			const light = Math.cos(at / 420 - y * 0.42) * wave * (y / (HIGH - 1));
			ctx.fillStyle = light > 0 ? `rgb(255 255 255 / ${light * 0.13})` : `rgb(0 0 0 / ${-light * 0.2})`;
			ctx.fillRect(left, y * UNIT, WIDE * UNIT, UNIT);
		}
		if (done >= cape.length) return;
		const cell = inOrder(done);
		const row = Math.floor(cell / WIDE);
		brush(ctx, ROOM * UNIT + shift(row) + (cell % WIDE) * UNIT, row * UNIT + UNIT / 2, cape[cell]);
	}

	$effect(() => {
		if (!canvas) return;
		void capes;
		if (!moving) {
			draw(0, 0);
			return;
		}
		const from = performance.now();
		let last = 0;
		let frame = requestAnimationFrame(function step(now) {
			frame = requestAnimationFrame(step);
			if (now - last < FRAME_MS || isResting()) return;
			last = now;
			const at = Math.max(0, now - from);
			draw(at, Math.min(1, at / 500) * 0.85);
		});
		return () => cancelAnimationFrame(frame);
	});

	onMount(() => {
		const eye = new IntersectionObserver((seen) => (watched = seen[seen.length - 1].isIntersecting));
		eye.observe(canvas!);
		return () => eye.disconnect();
	});
</script>

<canvas bind:this={canvas} width={ACROSS * UNIT} height={DOWN * UNIT} style:width="{width}px" aria-hidden="true"></canvas>

<style>
	canvas {
		display: block;
		flex-shrink: 0;
		height: auto;
		pointer-events: none;
	}
</style>
