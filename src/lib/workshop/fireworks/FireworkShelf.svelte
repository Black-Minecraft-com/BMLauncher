<script lang="ts">
	import { Check, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { SavedFirework } from './api.ts';
	import BurstIcon from './BurstIcon.svelte';
	import { SHAPES, tintCss, type Firework } from './design.ts';
	import { PRESETS } from './presets.ts';
	import type { FireworkStudio } from './studio.svelte.ts';

	let { studio }: { studio: FireworkStudio } = $props();

	let tab = $state<'star' | 'ready' | 'mine'>('star');
	let doomed = $state.raw<SavedFirework | null>(null);

	const tabs = $derived([
		{ id: 'star' as const, label: t('fireworks.star') },
		{ id: 'ready' as const, label: t('banners.tab.ready') },
		{ id: 'mine' as const, label: t('banners.tab.mine') }
	]);
	const nameOf = (id: string) => studio.kit?.dyes[id]?.name ?? id;
</script>

{#snippet dyes(chosen: readonly string[], onpick: (id: string) => void)}
	<div class="dyes">
		{#each studio.dyes as id (id)}
			{@const on = chosen.includes(id)}
			<button type="button" class="dye" class:dye--on={on} style:--dye={tintCss(id)} aria-label={nameOf(id)} aria-pressed={on} use:tip={{ text: nameOf(id), side: 'top' }} onclick={() => onpick(id)}>
				{#if on}<Check size={16} strokeWidth={3.5} />{/if}
			</button>
		{/each}
	</div>
{/snippet}

{#snippet tile(firework: Firework, name: string, on: boolean, onpick: () => void)}
	<button type="button" class="tile" class:tile--on={on} onclick={onpick}>
		<span class="tile__sky">
			{#each firework.bursts.slice(0, 2) as b, i (i)}<span class="tile__star" class:tile__star--small={i > 0}><BurstIcon shape={b.shape} colors={b.colors} /></span>{/each}
		</span>
		<span class="tile__name">{name}</span>
	</button>
{/snippet}

<section class="shelf">
	<Segments items={tabs} value={tab} label={t('fireworks.shelf')} onpick={(next) => (tab = next)} />
	<div class="scroll">
		{#if tab === 'star'}
			<h3>{t('fireworks.shape')}</h3>
			<div class="shapes">
				{#each SHAPES as shape (shape)}
					<button type="button" class="shape" class:shape--on={studio.burst.shape === shape} aria-pressed={studio.burst.shape === shape} onclick={() => studio.shape(shape)}>
						<span><BurstIcon {shape} colors={studio.burst.colors} /></span>{t(`fireworks.shape.${shape}`)}
					</button>
				{/each}
			</div>
			<h3>{t('fireworks.colors')}</h3>
			{@render dyes(studio.burst.colors, (id) => studio.color(id))}
			<h3>{t('fireworks.fades')}</h3>
			{@render dyes(studio.burst.fades, (id) => studio.fade(id))}
			<div class="flags">
				<Switch checked={studio.burst.trail} onchange={(on) => studio.flag('trail', on)}>{t('fireworks.trail')}</Switch>
				<Switch checked={studio.burst.twinkle} onchange={(on) => studio.flag('twinkle', on)}>{t('fireworks.twinkle')}</Switch>
			</div>
		{:else if tab === 'ready'}
			<div class="grid">
				{#each PRESETS as { id, firework } (id)}{@render tile(firework, t(`fireworks.ready.${id}`), false, () => studio.wear(firework))}{/each}
			</div>
		{:else}
			<div class="grid">
				{#each studio.shelf as saved (saved.id)}
					<div class="own">
						{@render tile(saved.firework, saved.name, saved.id === studio.savedId, () => studio.resume(saved))}
						<button type="button" class="bin" aria-label={t('fireworks.forget')} use:tip={{ text: t('ink.forgetYes'), side: 'top' }} onclick={() => (doomed = saved)}><Trash2 size={14} /></button>
					</div>
				{/each}
			</div>
			{#if studio.shelfReady && !studio.shelf.length}<p>{t('fireworks.noneSaved')}</p>{/if}
		{/if}
	</div>
</section>

{#if doomed}
	{@const { id } = doomed}
	<ConfirmDelete
		title={t('fireworks.forget')}
		text={t('fireworks.forgetText')}
		confirmLabel={t('ink.forgetYes')}
		onclose={() => (doomed = null)}
		onconfirm={() => {
			doomed = null;
			void studio.forget(id);
		}}
	/>
{/if}

<style>
	.shelf {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
	}

	.shelf > :global(.segments > button) {
		flex: 1;
		justify-content: center;
		padding-inline: 8px;
	}

	.scroll {
		min-height: 0;
		overflow: hidden auto;
		margin: 0 -4px;
		padding: 2px 4px 4px;
	}

	h3 {
		margin: 16px 2px 9px;
		color: var(--ui-text-strong);
		font: 800 14px/1.3 var(--ui-head);
	}

	h3:first-child {
		margin-top: 2px;
	}

	.shapes {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 7px;
	}

	.shape {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		padding: 7px 3px;
		border: 0;
		border-radius: 11px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 11px;
		font-weight: 650;
		line-height: 1.2;
		overflow-wrap: anywhere;
		cursor: pointer;
	}

	.shape span {
		width: 36px;
		padding: 4px;
		border-radius: 8px;
		background: #141a30;
	}

	.shape:hover {
		color: var(--ui-text-strong);
	}

	.shape--on {
		background: color-mix(in srgb, var(--ui-accent) 28%, var(--ui-field));
		color: var(--ui-text-strong);
	}

	.dyes {
		display: grid;
		grid-template-columns: repeat(8, minmax(0, 1fr));
		gap: 6px;
	}

	.dye {
		display: flex;
		align-items: center;
		justify-content: center;
		aspect-ratio: 1;
		padding: 0;
		border: 0;
		border-radius: 9px;
		background: var(--dye);
		color: #fff;
		cursor: pointer;
	}

	.dye :global(svg) {
		filter: drop-shadow(0 0 1px #000) drop-shadow(0 1px 1px #000);
	}

	.dye--on {
		outline: 3px solid var(--ui-accent);
		outline-offset: 1px;
	}

	.flags {
		display: grid;
		gap: 10px;
		margin-top: 18px;
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 10px;
	}

	.own {
		position: relative;
	}

	.tile {
		display: flex;
		flex-direction: column;
		gap: 6px;
		width: 100%;
		padding: 0;
		border: 0;
		background: none;
		color: var(--ui-text-soft);
		font: inherit;
		cursor: pointer;
	}

	.tile__sky {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		height: 82px;
		border-radius: 11px;
		background: #141a30;
	}

	.tile--on .tile__sky {
		outline: 3px solid var(--ui-accent);
	}

	.tile__star {
		width: 54px;
	}

	.tile__star--small {
		position: absolute;
		right: 6px;
		bottom: 6px;
		width: 27px;
	}

	.tile__name {
		overflow: hidden;
		width: 100%;
		font-size: 12px;
		font-weight: 650;
		text-align: center;
		text-overflow: ellipsis;
	}

	.tile:hover .tile__name {
		color: var(--ui-text-strong);
	}

	.bin {
		position: absolute;
		top: 5px;
		right: 5px;
		display: flex;
		padding: 5px;
		border: 0;
		border-radius: 7px;
		background: var(--ui-surface);
		color: var(--ui-text-soft);
		cursor: pointer;
	}

	.bin:hover {
		color: var(--ui-accent);
	}

	p {
		margin: 8px 4px;
		color: var(--ui-text-muted);
		font-size: 13px;
	}
</style>
