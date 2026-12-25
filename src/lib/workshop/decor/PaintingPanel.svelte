<script lang="ts">
	import { ImagePlus, RotateCcw } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import Slider from '#lib/ui/Slider.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import type { Painting } from './api.ts';
	import { DETAILS, MOST_ZOOM } from './design.ts';
	import type { DecorStudio } from './studio.svelte.ts';

	let { studio, painting, onchoose }: { studio: DecorStudio; painting: Painting; onchoose: () => void } = $props();

	let held = $state(false);
	let box = $state<HTMLElement | null>(null);

	const { shot } = $derived(studio);
	const details = $derived(DETAILS.map((d) => ({ id: String(d), label: t(`decor.detail.${d}`) })));

	function drag(e: PointerEvent) {
		if (!held || !box) return;
		studio.shove(e.movementX / box.clientWidth, e.movementY / box.clientHeight);
	}

	function zoom(value: number) {
		studio.edit({ zoom: Math.min(MOST_ZOOM, Math.max(1, value)) }, 'zoom');
	}

	const STEPS: Record<string, [number, number]> = { ArrowLeft: [-0.05, 0], ArrowRight: [0.05, 0], ArrowUp: [0, -0.05], ArrowDown: [0, 0.05] };

	function onKey(e: KeyboardEvent) {
		const step = STEPS[e.key];
		if (!step) return;
		e.preventDefault();
		studio.shove(...step);
	}

	function wheel(node: HTMLElement) {
		const turn = (e: WheelEvent) => {
			e.preventDefault();
			if (studio.shot) zoom(studio.shot.zoom * 1.1 ** -Math.sign(e.deltaY));
		};
		node.addEventListener('wheel', turn, { passive: false });
		return { destroy: () => node.removeEventListener('wheel', turn) };
	}
</script>

<h2>{painting.name}</h2>
<p>{t('decor.size', { wide: painting.wide, high: painting.high })}</p>

{#if shot}
	<div class="frame">
		<div
			class="crop"
			class:held
			role="slider"
			tabindex="0"
			aria-label={t('decor.shove')}
			aria-valuenow={Math.round(shot.x * 100)}
			style:aspect-ratio="{painting.wide} / {painting.high}"
			style:width="min(100%, {(210 * painting.wide) / painting.high}px)"
			bind:this={box}
			use:wheel
			onkeydown={onKey}
			onpointerdown={(e) => {
				if (e.button !== 0) return;
				held = true;
				e.currentTarget.setPointerCapture(e.pointerId);
			}}
			onpointermove={drag}
			onpointerup={() => (held = false)}
			onpointercancel={() => (held = false)}
		>
			<img src={studio.artOf(painting)} alt="" draggable="false" />
		</div>
	</div>
	<p class="hint">{t('decor.shove')}</p>
	<div class="row">
		<h3>{t('decor.zoom')}</h3>
		<Slider value={shot.zoom} min={1} max={MOST_ZOOM} step={0.05} label={t('decor.zoom')} valueText={`${Math.round(shot.zoom * 100)}%`} tone="var(--ui-accent)" oninput={zoom} onchange={zoom} />
	</div>
	<div class="row">
		<h3>{t('decor.detail')}</h3>
		<Segments items={details} value={String(shot.cells)} label={t('decor.detail')} onpick={(next) => studio.edit({ cells: Number(next) })} />
	</div>
	<Switch checked={shot.frame} onchange={(frame) => studio.edit({ frame })}>{t('decor.frame')}</Switch>
	<button type="button" class="ui-btn wide" onclick={onchoose}><ImagePlus size={17} />{t('decor.other')}</button>
	<button type="button" class="ui-btn wide" onclick={() => studio.restore()}><RotateCcw size={16} />{t('decor.restore')}</button>
{:else}
	<button type="button" class="blank" onclick={onchoose}>
		<ImagePlus size={34} />
		<b>{t('decor.choose')}</b>
		<span>{t('decor.chooseAbout')}</span>
	</button>
{/if}

<style>
	h2,
	h3 {
		margin: 0;
		color: var(--ui-text-strong);
		font: 800 17px/1.3 var(--ui-head);
		overflow-wrap: anywhere;
	}

	h3 {
		font-size: 14px;
	}

	p {
		margin: -8px 0 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	.frame {
		display: flex;
		justify-content: center;
		padding: 12px;
		border-radius: 13px;
		background: var(--ui-field);
	}

	.crop {
		cursor: grab;
		touch-action: none;
	}

	.held {
		cursor: grabbing;
	}

	.crop img {
		display: block;
		width: 100%;
		height: 100%;
		image-rendering: pixelated;
		pointer-events: none;
	}

	.hint {
		text-align: center;
	}

	.row {
		display: grid;
		gap: 8px;
	}

	.wide {
		height: 40px;
		flex-shrink: 0;
	}

	.blank {
		display: grid;
		justify-items: center;
		gap: 9px;
		padding: 34px 18px;
		border: 2px dashed var(--ui-text-soft);
		border-radius: 15px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		line-height: 1.5;
		text-align: center;
		cursor: pointer;
	}

	.blank b {
		color: var(--ui-text-strong);
		font: 800 16px/1.3 var(--ui-head);
	}

	.blank:hover {
		border-color: var(--ui-accent);
		background: var(--ui-chip);
	}
</style>
