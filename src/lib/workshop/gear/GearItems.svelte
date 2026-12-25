<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import ThingIcon from '../recipes/ThingIcon.svelte';
	import { armorSlots, suitPiece } from './advice.ts';
	import type { GearThing } from './api.ts';
	import type { GearStudio } from './studio.svelte.ts';

	let { studio }: { studio: GearStudio } = $props();

	const RANKS = ['netherite', 'diamond', 'iron', 'golden', 'copper', 'stone', 'chainmail', 'leather', 'wooden'];
	const KINDS = ['sword', 'axe', 'spear', 'pickaxe', 'shovel', 'hoe', 'helmet', 'chestplate', 'leggings', 'boots'];
	const splitOf = (id: string): [number, number] => {
		const at = id.lastIndexOf('_');
		const kind = KINDS.indexOf(id.slice(at + 1));
		const rank = RANKS.indexOf(id.slice(0, at));
		return kind < 0 || rank < 0 ? [-1, 0] : [kind, rank];
	};

	const armor = $derived(armorSlots.includes(studio.slot));
	const parts = $derived.by(() => {
		const single: GearThing[] = [];
		const kinds = new Map<number, GearThing[]>();
		for (const thing of studio.choices) {
			const [kind] = splitOf(thing.id);
			if (kind < 0) single.push(thing);
			else kinds.set(kind, [...(kinds.get(kind) ?? []), thing]);
		}
		const sets = [...kinds].sort(([a], [b]) => a - b).map(([, list]) => list.sort((a, b) => splitOf(a.id)[1] - splitOf(b.id)[1]));
		return armor ? [...sets, single] : [single, ...sets];
	});
</script>

{#snippet cell(thing: GearThing)}
	{@const on = studio.piece?.id === thing.id}
	<button type="button" class="item" class:item--on={on} aria-label={thing.name} aria-pressed={on} use:tip={{ text: thing.name, side: 'top' }} onclick={() => studio.put(on ? null : thing.id)}><ThingIcon {studio} id={thing.id} /></button>
{/snippet}

{#if armor && studio.suits.length}
	<h3>{t('gear.suits')}</h3>
	<div class="items">
		{#each studio.suits as suit (suit)}
			{@const id = suitPiece(suit, 'chest')}
			{@const label = t('gear.suit', { name: studio.name(id) })}
			<button type="button" class="item" class:item--on={studio.suit === suit} aria-label={label} aria-pressed={studio.suit === suit} use:tip={{ text: label, side: 'top' }} onclick={() => studio.putSuit(suit)}><ThingIcon {studio} {id} /></button>
		{/each}
	</div>
	<h3>{t(`gear.slot.${studio.slot}`)}</h3>
{/if}
{#each parts as list, i (i)}
	{#if list.length}<div class="items">{#each list as thing (thing.id)}{@render cell(thing)}{/each}</div>{/if}
{/each}

<style>
	h3 {
		margin: 4px 2px 8px;
		color: var(--ui-text-strong);
		font: 800 14px/1.3 var(--ui-head);
	}

	.items {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(46px, 1fr));
		gap: 4px;
		margin-bottom: 12px;
	}

	.item {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 46px;
		padding: 6px;
		border: 0;
		border-radius: 9px;
		background: var(--ui-field);
		cursor: pointer;
		transition: transform 0.18s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.item > :global(.icon) {
		max-width: 34px;
	}

	.item:hover {
		transform: translateY(-2px);
	}

	.item--on {
		background: var(--ui-accent-tint);
		box-shadow: inset 0 0 0 2.5px var(--ui-accent);
	}
</style>
