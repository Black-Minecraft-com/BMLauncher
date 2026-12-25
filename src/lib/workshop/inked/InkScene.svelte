<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { drawLine, LINE } from './glyphs.ts';
	import type { Chunk } from './ink.ts';
	import { CHAT_WIDE, type InkStudio } from './studio.svelte.ts';

	let { studio }: { studio: InkStudio } = $props();

	const ROW = 305;
	const FACE = ['p......p', 'pp....pp', 'pppppppp', 'ppkppkpp', 'ppkppkpp', 'pppccppp', 'pppppppp', '.pppppp.'];
	const PAINTS: Record<string, string> = { p: '#ec7fab', k: '#1a0b13', c: '#fff3f8' };

	let wide = $state(0);
	let high = $state(0);
	let canvas = $state<HTMLCanvasElement>();
	let icon = $state.raw<HTMLImageElement | null>(null);

	const { place, lines, design, item, face } = $derived(studio);
	const bold = $derived(design.styles.includes('bold'));
	const lead = $derived(place === 'server' ? '<Pixel> ' : '');
	const widths = $derived((void studio.learned, lines.map((l) => l.reduce((sum, c) => sum + (face?.wide(c.text, bold) ?? 0), 0))));
	const size = $derived.by((): [number, number] => {
		const longest = Math.max(20, ...widths);
		if (place === 'item') return [Math.max(longest + 10, 60), 46];
		if (place === 'motd') return [Math.min(ROW + 6, Math.max(190, longest + 48)), 42];
		return [Math.min(CHAT_WIDE + 60, longest + (face?.wide(lead) ?? 0) + 10), (Math.min(lines.length, 6) + 1) * LINE + 4];
	});
	const ratio = $derived(Math.max(1, wide && globalThis.devicePixelRatio));
	const room = $derived(Math.min((wide * ratio * 0.94) / size[0], (high * ratio * 0.62) / size[1]));
	const scale = $derived(Math.max(0.5, room < 2 ? Math.floor(room * 4) / 4 : Math.min(7 * ratio, Math.floor(room))));

	$effect(() => {
		const art = item?.art;
		if (!art) return;
		const image = new Image();
		image.onload = () => (icon = image);
		image.src = art;
	});

	function draw(pen: CanvasRenderingContext2D) {
		if (!face) return;
		const [w, h] = size;
		pen.clearRect(0, 0, w * scale, h * scale);
		pen.imageSmoothingEnabled = false;
		const box = (color: string, x: number, y: number, bw: number, bh: number) => {
			pen.fillStyle = color;
			pen.fillRect(Math.round(x * scale), Math.round(y * scale), Math.round(bw * scale), Math.round(bh * scale));
		};
		const line = (chunks: readonly Chunk[], x: number, y: number, shadow = true) => drawLine(pen, face, chunks, design.styles, { x, y, scale, shadow });
		const plain = (text: string, color: string, x: number, y: number) => drawLine(pen, face, [{ text, color }], [], { x, y, scale, shadow: true });
		if (place === 'item') {
			box('#1a0b13', 0, 24, 22, 22);
			box('#8b8b8b', 1, 25, 20, 20);
			box('#6f6f6f', 1, 25, 20, 1);
			box('#6f6f6f', 1, 25, 1, 20);
			if (icon) pen.drawImage(icon, 0, 0, icon.width, icon.width, 3 * scale, 27 * scale, 16 * scale, 16 * scale);
			box('#5b2a78', 0, 0, w, 19);
			box('#17091f', 1, 1, w - 2, 17);
			if (lines[0]) line(lines[0], 5, 6);
		} else if (place === 'motd') {
			box('#ffffff', 0, 0, w, h);
			box('#0b0b0f', 1, 1, w - 2, h - 2);
			box('#3a4152', 4, 5, 32, 32);
			FACE.forEach((row, y) => [...row].forEach((c, x) => c !== '.' && box(PAINTS[c], 4 + 4 + x * 3, 5 + 5 + y * 3, 3, 3)));
			plain('Pixel Craft', '#ffffff', 39, 5);
			for (let i = 0; i < 5; i++) box('#55ff55', w - 15 + i * 2, 12 - 1 - i * 1.4, 1, 1 + i * 1.4);
			const crowd = '7/20';
			plain(crowd, '#aaaaaa', w - 19 - face.wide(crowd), 5);
			lines.slice(0, 2).forEach((chunks, i) => line(chunks, 39, 17 + i * LINE));
		} else {
			box('rgb(0 0 0 / 0.55)', 0, 0, w, h);
			plain('<Pixel> :)', '#ffffff', 4, 3);
			const from = face.wide(lead);
			if (lead) plain(lead, '#ffffff', 4, 3 + LINE);
			lines.slice(0, 6).forEach((chunks, i) => line(chunks, 4 + (i ? 0 : from), 3 + LINE * (i + 1)));
		}
	}

	$effect(() => {
		if (!canvas) return;
		canvas.width = size[0] * scale;
		canvas.height = size[1] * scale;
		const pen = canvas.getContext('2d')!;
		void studio.learned;
		draw(pen);
		if (!design.styles.includes('obfuscated')) return;
		const beat = setInterval(() => draw(pen), 70);
		return () => clearInterval(beat);
	});
</script>

<div class="scene" role="img" aria-label="{t(`ink.place.${place}`)}: {studio.rows.join(' ')}" bind:clientWidth={wide} bind:clientHeight={high}>
	<canvas bind:this={canvas} style:width="{(size[0] * scale) / ratio}px"></canvas>
</div>

<style>
	.scene {
		position: absolute;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		padding-bottom: 46px;
	}

	canvas {
		display: block;
		image-rendering: pixelated;
	}
</style>
