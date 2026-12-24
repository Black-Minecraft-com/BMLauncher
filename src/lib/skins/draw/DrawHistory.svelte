<script lang="ts">
	import { Eraser, Flag, PaintBucket, Paintbrush, Palette, PersonStanding, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { drawing, type Moment } from './drawing.svelte.ts';
	import { THUMB, bestLook, drawThumb } from './thumb.ts';

	const ICONS = { brush: Paintbrush, eraser: Eraser, fill: PaintBucket, recolor: Palette, arms: PersonStanding };

	const moments = $derived(drawing.moments());
	const shown = $derived(moments.toReversed());

	const label = (m: Moment) => (!m.note ? t('draw.historyStart') : m.note.kind === 'arms' ? t('skins.arms') : t(`draw.tool.${m.note.kind}`));

	function picture(canvas: HTMLCanvasElement, m: Moment) {
		const { pixels, variant } = m.state;
		drawThumb(canvas, pixels, variant, bestLook(moments[m.at - 1]?.state.pixels ?? null, pixels, variant));
	}

	function reveal(el: HTMLElement, now: boolean) {
		const show = (on: boolean) => on && el.scrollIntoView({ block: 'nearest' });
		show(now);
		return { update: show };
	}
</script>

<section class="history" aria-label={t('draw.history')}>
	<header>
		<h3>{t('draw.history')}</h3>
		<button type="button" class="ui-icon-btn" aria-label={t('common.close')} onclick={() => (drawing.looking = false)}><X size={16} /></button>
	</header>
	<div class="steps">
		{#each shown as m (m.at)}
			{@const Icon = m.note ? ICONS[m.note.kind] : Flag}
			{@const now = m.at === drawing.at}
			<button type="button" class="step" class:step--now={now} class:step--later={m.at > drawing.at} aria-current={now ? 'step' : undefined} use:reveal={now} onclick={() => drawing.jump(m.at)}>
				{#key m.state.pixels}
					<canvas width={THUMB.wide * THUMB.detail} height={THUMB.high * THUMB.detail} use:picture={m}></canvas>
				{/key}
				<span class="step__name"><Icon size={13} />{label(m)}</span>
				{#if m.note?.color}<i style:background="rgb({m.note.color.join(' ')})"></i>{/if}
			</button>
		{/each}
	</div>
</section>

<style>
	.history {
		display: flex;
		flex-direction: column;
		gap: 10px;
		min-height: 0;
		padding: 12px;
		border-radius: 15px;
		background: var(--ui-surface);
	}

	header {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	h3 {
		margin: 0;
		color: var(--ui-text-strong);
		font-family: var(--ui-head);
		font-size: 16px;
		font-weight: 800;
	}

	.steps {
		display: grid;
		flex: 1;
		grid-template-columns: 1fr 1fr;
		align-content: start;
		gap: 9px;
		min-height: 0;
		margin: -4px;
		padding: 4px;
		overflow-y: auto;
	}

	.step {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 7px;
		min-width: 0;
		padding: 9px 5px 8px;
		border: 0;
		border-radius: 13px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 12px;
		font-weight: 600;
		cursor: pointer;
	}

	.step:hover {
		background: var(--ui-surface-hover);
	}

	.step canvas {
		width: 54px;
		aspect-ratio: 18 / 34;
		border-radius: 8px;
		background: #6c6f78;
	}

	.step i {
		position: absolute;
		top: 7px;
		right: 7px;
		width: 14px;
		height: 14px;
		border-radius: 50%;
		box-shadow: 0 0 0 2px var(--ui-ink);
	}

	.step__name {
		display: flex;
		align-items: center;
		gap: 4px;
		max-width: 100%;
		overflow: hidden;
		white-space: nowrap;
	}

	.step--now,
	.step--now:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
	}

	.step--later:not(:hover) {
		opacity: 0.45;
	}
</style>
