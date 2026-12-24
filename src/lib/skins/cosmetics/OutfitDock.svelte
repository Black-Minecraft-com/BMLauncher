<script lang="ts">
	import { fly } from 'svelte/transition';
	import { Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { Variant } from '../api';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { skinUi } from '../skinUi.svelte.ts';
	import { dyeName, itemName, type Slot } from './catalog';
	import TickerText from './TickerText.svelte';
	import { figure } from './shots';
	import WornChip from './WornChip.svelte';
	import { wardrobe } from './wardrobe.svelte.ts';

	let { url, variant }: { url: string; variant: Variant } = $props();

	let look = $state<string | null>(null);

	const worn = $derived(wardrobe.worn);
	const pick = $derived(skinUi.dock);
	const target = $derived<Slot | 'all'>(pick !== 'all' && wardrobe.wearing[pick] ? pick : 'all');
	const paintable = $derived(worn.filter((item) => item.model && (target === 'all' || item.slot === target)));
	const shared = (pick: (item: (typeof worn)[number]) => string | undefined) => (new Set(paintable.map(pick)).size === 1 ? (pick(paintable[0]) ?? null) : undefined);
	const dye = $derived(shared((item) => item.dye?.id));
	const chosenDye = $derived(wardrobe.dyes.find((paint) => paint.id === dye));
	const lettered = $derived(worn.find((item) => item.ticker));

	$effect(() => {
		if (!worn.length) return;
		let alive = true;
		figure(url, variant, wardrobe.wearing)
			.then((shot) => {
				if (alive && shot) look = shot;
			})
			.catch(() => undefined);
		return () => {
			alive = false;
		};
	});
</script>

<div class="dock">
	{#if lettered}
		<TickerText item={lettered} />
	{/if}

	{#if worn.length}
		<div class="panel" transition:fly={{ y: -4, duration: 160 }}>
			<div class="row" role="group" aria-label={t('cosmetics.worn')}>
				<span class="label">{t('cosmetics.worn')}</span>
				<button type="button" class="chip chip--all" class:chip--active={target === 'all'} aria-pressed={target === 'all'} aria-label={t('cosmetics.targetAll')} onclick={() => (skinUi.dock = 'all')} use:tip={{ text: t('cosmetics.targetAll'), side: 'top' }}>
					{#if look}<img src={look} alt="" draggable="false" />{/if}
				</button>
				{#each worn as item (item.id)}
					<WornChip {item} {url} {variant} active={target === item.slot} onpick={() => (skinUi.dock = item.slot)} onremove={() => wardrobe.toggle(item)} />
				{/each}
				{#if worn.length > 1}
					<button type="button" class="chip chip--off" aria-label={t('cosmetics.takeOffAll')} onclick={() => wardrobe.undress()} use:tip={{ text: t('cosmetics.takeOffAll'), side: 'top' }}>
						<Trash2 size={15} />
					</button>
				{/if}
			</div>

			{#if paintable.length}
				<div class="row" role="group" aria-label={t('cosmetics.dye')}>
					<span class="label label--line">{t(target === 'all' ? 'cosmetics.dyeAll' : 'cosmetics.dye')}: <b>{chosenDye ? dyeName(chosenDye) : dye === null ? t('cosmetics.dyeNone') : ''}</b></span>
					<button
						type="button"
						class="dye dye--none"
						class:dye--active={dye === null}
						aria-pressed={dye === null}
						aria-label={t('cosmetics.dyeNone')}
						onclick={() => wardrobe.paint(undefined, target)}
						use:tip={{ text: t('cosmetics.dyeNone'), side: 'top' }}
					></button>
					{#each wardrobe.dyes as paint (paint.id)}
						<button
							type="button"
							class="dye"
							class:dye--active={dye === paint.id}
							style:background="linear-gradient(145deg, {paint.colors.slice(1).toReversed().join(', ')})"
							aria-pressed={dye === paint.id}
							aria-label={dyeName(paint)}
							onclick={() => wardrobe.paint(paint, target)}
							use:tip={{ text: dyeName(paint), side: 'top' }}
						></button>
					{/each}
				</div>
			{/if}
		</div>
	{:else}
		<div class="bare" in:fly={{ y: -4, duration: 160 }}>
			<PixelSays>{t('cosmetics.bare')}</PixelSays>
		</div>
	{/if}
</div>

<style>
	.bare {
		width: 100%;
	}

	.dock {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 10px;
		width: 100%;
		max-width: 460px;
		margin-top: 10px;
	}

	.panel {
		display: flex;
		flex-direction: column;
		gap: 8px;
		width: 100%;
		padding: 8px 12px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 7px;
	}

	.label {
		min-width: 62px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.chip {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 2px;
		width: 44px;
		height: 44px;
		padding: 0;
		border: 0;
		border-radius: var(--ui-radius);
		background: var(--ui-surface-hover);
		color: var(--ui-text-soft);
		font: inherit;
		cursor: pointer;
	}

	.chip--off {
		width: 30px;
		height: 30px;
	}

	.chip--all {
		padding: 3px;
		background: linear-gradient(145deg, #8b5cf6, #ec4899 55%, #f97316);
	}

	.chip--all img {
		width: 100%;
		height: 100%;
		object-fit: contain;
		filter: drop-shadow(0 1px 2px rgb(0 0 0 / 0.45));
		pointer-events: none;
	}

	.chip--all.chip--active {
		box-shadow:
			0 0 0 2px var(--ui-surface),
			0 0 0 4px var(--ui-accent);
	}

	.chip--active {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
		color: var(--ui-text-strong);
	}

	.chip:focus-visible,
	.dye:focus-visible {
		outline: 2px solid var(--ui-accent);
		outline-offset: 2px;
	}

	.dye {
		width: 22px;
		height: 22px;
		padding: 0;
		border: 0;
		border-radius: 50%;
		box-shadow: var(--ui-glass);
		cursor: pointer;
		transition: transform 0.15s ease;
	}

	.dye:hover {
		transform: scale(1.18);
	}

	.dye--none {
		background: linear-gradient(135deg, var(--ui-surface-hover) 45%, var(--ui-text-muted) 45% 55%, var(--ui-surface-hover) 55%);
	}

	.dye--active {
		outline: 2px solid var(--ui-accent);
		outline-offset: 2px;
	}

	.label--line {
		flex-basis: 100%;
	}

	.label--line b {
		color: var(--ui-text-strong);
		font-weight: 600;
	}


	@media (prefers-reduced-motion: reduce) {
		.dye:hover {
			transform: none;
		}
	}
</style>
