<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { drawing } from './drawing.svelte.ts';
	import { nextFocus } from './focus.ts';
	import { findRegion, type PartName } from './layout.ts';

	const WIDE = 18;
	const HIGH = 34;
	const DETAIL = 6;

	let canvas: HTMLCanvasElement;

	const slim = $derived(drawing.variant === 'slim');
	const places = $derived<Record<PartName, [number, number, number, number]>>({
		rightLeg: [5, 21, 4, 12],
		leftLeg: [9, 21, 4, 12],
		body: [5, 9, 8, 12],
		rightArm: slim ? [2, 9, 3, 12] : [1, 9, 4, 12],
		leftArm: slim ? [13, 9, 3, 12] : [13, 9, 4, 12],
		head: [5, 1, 8, 8]
	});
	const names = $derived(Object.keys(places) as PartName[]);

	$effect(() => {
		void drawing.version;
		const pen = canvas.getContext('2d')!;
		pen.setTransform(1, 0, 0, 1, 0, 0);
		pen.clearRect(0, 0, canvas.width, canvas.height);
		pen.setTransform(DETAIL, 0, 0, DETAIL, 0, 0);
		pen.imageSmoothingEnabled = false;
		for (const part of names) {
			const [x, y, w, h] = places[part];
			pen.globalAlpha = drawing.parts.includes(part) ? 1 : 0.22;
			for (const layer of ['inner', 'outer'] as const) {
				if (layer === 'outer' && drawing.layer === 'inner') continue;
				const r = findRegion(drawing.layout, part, layer, 'front');
				const grow = layer === 'outer' ? 0.3 : 0;
				pen.drawImage(drawing.live.canvas, r.u, r.v, r.w, r.h, x - grow, y - grow, w + grow * 2, h + grow * 2);
			}
		}
		pen.globalAlpha = 1;
	});
</script>

<div class="doll" style:aspect-ratio="{WIDE} / {HIGH}">
	<canvas bind:this={canvas} width={WIDE * DETAIL} height={HIGH * DETAIL}></canvas>
	{#each names as part (part)}
		{@const [x, y, w, h] = places[part]}
		<button
			type="button"
			class="part"
			aria-label={t(`draw.part.${part}`)}
			aria-pressed={drawing.focus !== 'all' && drawing.parts.includes(part)}
			style:left="{(x / WIDE) * 100}%"
			style:top="{(y / HIGH) * 100}%"
			style:width="{(w / WIDE) * 100}%"
			style:height="{(h / HIGH) * 100}%"
			onclick={() => (drawing.focus = nextFocus(drawing.focus, part))}
		></button>
	{/each}
</div>

<style>
	.doll {
		position: relative;
		flex-shrink: 0;
		align-self: flex-start;
		width: var(--doll-wide, 84px);
		border-radius: 11px;
		background: #6c6f78;
	}

	canvas {
		display: block;
		width: 100%;
		height: 100%;
	}

	.part {
		position: absolute;
		padding: 0;
		border: 0;
		border-radius: 3px;
		background: transparent;
		box-shadow: inset 0 0 0 1px rgb(20 18 26 / 0.28);
		cursor: pointer;
	}

	.part:hover {
		box-shadow: 0 0 0 2px #fff;
	}

	.part[aria-pressed='true'] {
		box-shadow: 0 0 0 2px var(--ui-accent);
	}
</style>
