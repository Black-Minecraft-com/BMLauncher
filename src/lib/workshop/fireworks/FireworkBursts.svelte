<script lang="ts">
	import { Plus, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import BurstIcon from './BurstIcon.svelte';
	import { MOST_FLIGHT } from './design.ts';
	import type { FireworkStudio } from './studio.svelte.ts';

	let { studio }: { studio: FireworkStudio } = $props();

	const flights = Array.from({ length: MOST_FLIGHT }, (_, i) => ({ id: String(i + 1), label: String(i + 1) }));
</script>

<section class="bursts" aria-label={t('fireworks.bursts')}>
	<h2>{t('fireworks.bursts')}</h2>
	<div class="list">
		{#each studio.firework.bursts as burst, i (i)}
			<div class="row" class:row--on={studio.picked === i}>
				<button type="button" class="pick" aria-pressed={studio.picked === i} onclick={() => studio.pick(i)}>
					<span class="mini"><BurstIcon shape={burst.shape} colors={burst.colors} /></span>
					<span>{t(`fireworks.shape.${burst.shape}`)}</span>
				</button>
				{#if studio.firework.bursts.length > 1}
					<button type="button" class="bin" aria-label={t('fireworks.remove')} use:tip={{ text: t('fireworks.remove'), side: 'right' }} onclick={() => studio.remove(i)}><Trash2 size={15} /></button>
				{/if}
			</div>
		{/each}
		<button type="button" class="ui-btn add" onclick={() => studio.add()}><Plus size={16} />{t('fireworks.add')}</button>
	</div>
	<h2>{t('fireworks.flight')}</h2>
	<Segments items={flights} value={String(studio.firework.flight)} label={t('fireworks.flight')} onpick={(next) => studio.flight(Number(next))} />
</section>

<style>
	.bursts {
		display: flex;
		flex-direction: column;
		gap: 10px;
		min-height: 0;
		overflow: hidden auto;
		padding: 14px 12px;
		border-radius: 18px;
		background: var(--ui-surface);
	}

	h2 {
		margin: 0 4px;
		color: var(--ui-text-strong);
		font: 800 16px/1.3 var(--ui-head);
	}

	.list {
		display: grid;
		gap: 7px;
		margin-bottom: 6px;
	}

	.row {
		display: flex;
		align-items: center;
		border-radius: 12px;
		background: var(--ui-field);
	}

	.row--on {
		background: color-mix(in srgb, var(--ui-accent) 24%, var(--ui-field));
	}

	.pick {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 10px;
		min-width: 0;
		padding: 7px 8px;
		border: 0;
		border-radius: inherit;
		background: none;
		color: var(--ui-text-strong);
		font: 650 13px/1.25 inherit;
		font-family: inherit;
		text-align: left;
		cursor: pointer;
	}

	.mini {
		width: 36px;
		flex-shrink: 0;
		padding: 3px;
		border-radius: 8px;
		background: #141a30;
	}

	.bin {
		display: flex;
		padding: 9px;
		border: 0;
		background: none;
		color: var(--ui-text-muted);
		cursor: pointer;
	}

	.bin:hover {
		color: var(--ui-accent);
	}

	.add {
		height: 38px;
	}

	.bursts :global(.segments > button) {
		flex: 1;
		justify-content: center;
	}
</style>
