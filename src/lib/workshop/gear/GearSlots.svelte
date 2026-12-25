<script lang="ts">
	import { Footprints, HardHat, Shield, Shirt, Swords, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Checkbox from '#lib/ui/Checkbox.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import ThingIcon from '../recipes/ThingIcon.svelte';
	import { MOST_COUNT, SLOTS, type Slot } from './design.ts';
	import Legs from './Legs.svelte';
	import Stepper from './Stepper.svelte';
	import { iconOf, type GearStudio } from './studio.svelte.ts';

	let { studio, onslot }: { studio: GearStudio; onslot: (slot: Slot) => void } = $props();

	const EMPTY = { head: HardHat, chest: Shirt, legs: Legs, feet: Footprints, hand: Swords, off: Shield };
</script>

<section class="slots">
	<h2>{t('gear.slots')}</h2>
	<div class="list">
		{#each SLOTS as slot (slot)}
			{@const piece = studio.dressed[slot]}
			{@const Empty = EMPTY[slot]}
			<div class="slot" class:slot--on={studio.slot === slot}>
				<button type="button" class="pick" aria-pressed={studio.slot === slot} onclick={() => onslot(slot)}>
					<span class="cell">{#if piece}<ThingIcon {studio} id={iconOf(piece)} count={piece.count} />{:else}<Empty size={20} />{/if}</span>
					<span class="words"><small>{t(`gear.slot.${slot}`)}</small><b>{piece ? studio.name(piece.id) : t('gear.empty')}</b></span>
				</button>
				{#if piece}
					<button type="button" class="off" aria-label={t('gear.takeOff')} use:tip={{ text: t('gear.takeOff'), side: 'right' }} onclick={() => { onslot(slot); studio.put(null); }}><X size={14} strokeWidth={3} /></button>
				{/if}
			</div>
		{/each}
	</div>
	{#if studio.piece}
		<div class="more">
			<div class="line"><span>{t('gear.count')}</span><Stepper value={studio.piece.count} most={MOST_COUNT} label={t('gear.count')} onset={(n) => studio.amount(n)} /></div>
			<Checkbox checked={studio.piece.forever} onchange={(forever) => studio.edit({ forever })}>{t('gear.forever')}</Checkbox>
		</div>
	{/if}
</section>

<style>
	.slots {
		display: flex;
		flex-direction: column;
		gap: 11px;
		min-height: 0;
		padding: 14px 12px;
		overflow: hidden auto;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	h2 {
		margin: 0 3px;
		color: var(--ui-text-strong);
		font: 800 15px/1.3 var(--ui-head);
	}

	.list {
		display: grid;
		gap: 7px;
	}

	.slot {
		position: relative;
		border-radius: 12px;
		background: var(--ui-field);
	}

	.slot--on {
		box-shadow: inset 0 0 0 2.5px var(--ui-accent);
	}

	.pick {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		min-height: 54px;
		padding: 7px 26px 7px 9px;
		border: 0;
		border-radius: 12px;
		background: none;
		color: var(--ui-text-soft);
		font: inherit;
		text-align: left;
		cursor: pointer;
	}

	.cell {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		flex-shrink: 0;
	}

	.words {
		display: grid;
		gap: 1px;
		min-width: 0;
	}

	small {
		font-size: 11px;
		font-weight: 600;
	}

	b {
		color: var(--ui-text-strong);
		font-size: 12.5px;
		line-height: 1.25;
		overflow-wrap: anywhere;
	}

	.off {
		position: absolute;
		top: 6px;
		right: 6px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		padding: 0;
		border: 0;
		border-radius: 6px;
		background: none;
		color: var(--ui-text-soft);
		cursor: pointer;
	}

	.off:hover {
		background: var(--ui-ink);
		color: #ffffff;
	}

	.more {
		display: grid;
		gap: 11px;
		margin-top: auto;
		padding: 12px 4px 0;
		border-top: 2px dashed var(--ui-line);
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 700;
	}

	.line {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	@media (max-width: 1140px) {
		.slots {
			padding: 12px 8px;
		}

		.pick {
			gap: 7px;
			padding-left: 7px;
		}

		.cell {
			width: 28px;
		}
	}
</style>
