<script lang="ts">
	import { i18n, t } from '#lib/i18n/index.svelte.ts';
	import Slider from '#lib/ui/Slider.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { TICKS, type Oven } from './design.ts';
	import { ovenSeconds } from './dialect.ts';
	import { BLOCKS, OVEN_BLOCKS } from './scene.ts';
	import type { RecipeStudio } from './studio.svelte.ts';
	import ThingIcon from './ThingIcon.svelte';

	let { studio }: { studio: RecipeStudio } = $props();

	const LONGEST = 60;
	const RICHEST = 10;
	const { recipe, dialect } = $derived(studio);
	const number = $derived((value: number) => value.toLocaleString(i18n.locale, { maximumFractionDigits: 1 }));
	const seconds = $derived(recipe.time / TICKS);
	const block = (id: string) => studio.kit?.stations[id] ?? id;
	const lasts = (oven: Oven) => t('recipes.seconds', { n: number(ovenSeconds(dialect!, oven, recipe.time)) });
</script>

<section class="side">
	<div class="stations" role="tablist" aria-label={t('recipes.where')}>
		{#each studio.stations as station (station)}
			<button type="button" role="tab" class="station" class:station--on={recipe.station === station} aria-selected={recipe.station === station} onclick={() => studio.go(station)}>
				<span class="station__icon"><ThingIcon {studio} id={BLOCKS[station]} /></span>
				<span>{block(BLOCKS[station])}</span>
			</button>
		{/each}
	</div>

	<div class="options">
		{#if recipe.station === 'table'}
			<Switch checked={recipe.loose} hint={t('recipes.looseHint')} onchange={(on) => studio.loosen(on)}>{t('recipes.loose')}</Switch>
		{:else if recipe.station === 'furnace' && dialect}
			<div class="ovens" role="group" aria-label={t('recipes.ovens')}>
				<span class="label">{t('recipes.ovens')}</span>
				{#each studio.ovens as oven (oven)}
					<button type="button" class="oven" class:oven--on={recipe.ovens.includes(oven)} aria-pressed={recipe.ovens.includes(oven)} onclick={() => studio.heat(oven)}>
						<span class="oven__icon"><ThingIcon {studio} id={OVEN_BLOCKS[oven]} /></span>
						<span class="oven__name">{block(OVEN_BLOCKS[oven])}</span>
						{#if recipe.ovens.includes(oven)}<b>{lasts(oven)}</b>{/if}
					</button>
				{/each}
			</div>
			<div class="dial">
				<span class="label">{t('recipes.time')}</span>
				<Slider value={Math.min(LONGEST, seconds)} min={1} max={LONGEST} step={1} label={t('recipes.time')} valueText={t('recipes.seconds', { n: number(seconds) })} tone="var(--ui-accent)" oninput={(n) => studio.tune({ time: n * TICKS }, false)} onchange={(n) => studio.tune({ time: n * TICKS }, true)} />
			</div>
			<div class="dial">
				<span class="label">{t('recipes.xp')}</span>
				<Slider value={Math.min(RICHEST, recipe.xp)} min={0} max={RICHEST} step={0.1} label={t('recipes.xp')} valueText={number(recipe.xp)} tone="#73b454" oninput={(n) => studio.tune({ xp: Math.round(n * 10) / 10 }, false)} onchange={(n) => studio.tune({ xp: Math.round(n * 10) / 10 }, true)} />
			</div>
		{:else}
			<p class="note">{t(recipe.station === 'cutter' ? 'recipes.cutterNote' : 'recipes.smithNote')}</p>
		{/if}
		{#if studio.usual.length}
			<Switch checked={recipe.alone} hint={t('recipes.onlyHint', { n: studio.usual.length })} onchange={(on) => studio.only(on)}>{t('recipes.only')}</Switch>
		{/if}
	</div>
</section>

<style>
	.side {
		display: flex;
		flex-direction: column;
		gap: 16px;
		min-height: 0;
		overflow: hidden auto;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.stations {
		display: grid;
		gap: 6px;
	}

	.station,
	.oven {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 7px 9px;
		border: 0;
		border-radius: 11px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 14px;
		font-weight: 700;
		line-height: 1.2;
		overflow-wrap: anywhere;
		text-align: left;
		cursor: pointer;
	}

	.station:hover,
	.oven:hover {
		background: var(--ui-field);
		color: var(--ui-text-strong);
	}

	.station--on,
	.station--on:hover {
		background: var(--ui-accent);
		color: var(--ui-on-accent);
	}

	.station__icon {
		width: 34px;
		flex-shrink: 0;
	}

	.options {
		display: grid;
		gap: 15px;
		padding: 14px 3px 2px;
		border-top: 2px solid var(--ui-line);
	}

	.label {
		display: block;
		margin-bottom: 7px;
		color: var(--ui-text-soft);
		font-size: 13px;
		font-weight: 600;
	}

	.ovens {
		display: grid;
		gap: 4px;
	}

	.oven {
		padding: 5px 8px;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.oven__icon {
		width: 24px;
		flex-shrink: 0;
		opacity: 0.55;
	}

	.oven__name {
		flex: 1;
	}

	.oven b {
		font-size: 12px;
		white-space: nowrap;
	}

	.oven--on {
		background: var(--ui-field);
		box-shadow: inset 0 0 0 2px var(--ui-accent);
		color: var(--ui-text-strong);
	}

	.oven--on .oven__icon {
		opacity: 1;
	}

	.note {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}
</style>
