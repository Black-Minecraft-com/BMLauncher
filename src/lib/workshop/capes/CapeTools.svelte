<script lang="ts">
	import { Brush, FlipVertical2, PaintBucket, Pipette } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import ColorField from '#lib/skins/draw/ColorField.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { CapeStudio, Tool } from './studio.svelte.ts';

	let { studio }: { studio: CapeStudio } = $props();

	const TOOLS = [
		{ id: 'brush', icon: Brush, key: 'B' },
		{ id: 'fill', icon: PaintBucket, key: 'G' },
		{ id: 'pipette', icon: Pipette, key: 'I' }
	] as const satisfies readonly { id: Tool; icon: typeof Brush; key: string }[];
	const PAINTS = ['#ffffff', '#c3c7cf', '#6f7178', '#14161a', '#e4473f', '#f7873a', '#ffd43b', '#6cc04a', '#2aa889', '#3b9be8', '#3454c5', '#7d4bd1', '#ec7fab', '#8a5f3c', '#5b2f1c'];
</script>

<section class="tools">
	<div class="row" role="toolbar" aria-label={t('draw.tools')}>
		{#each TOOLS as { id, icon: Icon, key } (id)}
			<button type="button" class="tool" class:tool--on={studio.tool === id} aria-pressed={studio.tool === id} aria-label={t(`draw.tool.${id}`)} use:tip={{ text: `${t(`draw.tool.${id}`)} · ${key}`, side: 'bottom' }} onclick={() => (studio.tool = id)}><Icon size={19} /></button>
		{/each}
		<button type="button" class="tool" class:tool--on={studio.mirror} aria-pressed={studio.mirror} aria-label={t('draw.mirror')} use:tip={{ text: t('draw.mirrorHint'), side: 'bottom' }} onclick={() => (studio.mirror = !studio.mirror)}><FlipVertical2 size={19} /></button>
	</div>
	<h2>{t('draw.color')}</h2>
	<ColorField value={studio.color} onpick={(next) => (studio.color = next)} />
	<div class="paints">
		{#each PAINTS as color (color)}
			<button type="button" class="paint" class:paint--on={studio.paint === color} style:background={color} aria-label={color} onclick={() => studio.take(color)}></button>
		{/each}
	</div>
	<h2>{t('capes.colors')}</h2>
	<div class="paints">
		{#each studio.colors as color (color)}
			<button type="button" class="paint" class:paint--on={studio.paint === color} style:background={color} aria-label={color} onclick={() => studio.take(color)}></button>
		{/each}
	</div>
</section>

<style>
	.tools {
		display: flex;
		align-self: start;
		max-height: 100%;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		overflow: hidden auto;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
	}

	.row {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		gap: 7px;
	}

	.tool {
		display: grid;
		place-items: center;
		height: 38px;
		padding: 0;
		border: 0;
		border-radius: 10px;
		background: var(--ui-chip);
		color: var(--ui-text-soft);
		cursor: pointer;
	}

	.tool:hover {
		color: var(--ui-text-strong);
	}

	.tool--on,
	.tool--on:hover {
		background: var(--ui-accent);
		color: var(--ui-on-accent);
	}

	h2 {
		margin: 4px 2px -3px;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 700;
	}

	.paints {
		display: grid;
		grid-template-columns: repeat(5, 1fr);
		gap: 7px;
	}

	.paint {
		aspect-ratio: 1;
		padding: 0;
		border: 0;
		border-radius: 8px;
		cursor: pointer;
	}

	.paint:hover {
		box-shadow: 0 0 0 2px var(--ui-text-soft);
	}

	.paint--on,
	.paint--on:hover {
		box-shadow:
			0 0 0 2px var(--ui-surface),
			0 0 0 4px var(--ui-accent);
	}
</style>
