<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { Variant } from '../api';
	import { snapshot } from '../preview';
	import { SLOTS, type Slot } from './catalog';
	import PinnedTabs from '../PinnedTabs.svelte';
	import { skinUi } from '../skinUi.svelte.ts';
	import { fresh } from './fresh.svelte.ts';
	import { emblem } from './shots';
	import { TINTS } from './tints';
	import { wardrobe } from './wardrobe.svelte.ts';

	let { url, variant }: { url: string; variant: Variant } = $props();

	const FACES: Record<Slot, string> = { hat: 'wizard_hat', hair: 'two_comets', ears: 'bunny_ears', face: 'pixel_shades', shoulder: 'pixel_buddy', back: 'angel_wings', tail: 'fox_tail', wrist: 'pocket_sun', aura: 'hearts' };

	function news(s: Slot | 'all'): number {
		return fresh.count(s === 'all' ? wardrobe.items : wardrobe.items.filter((item) => item.slot === s));
	}

	const ALL = ['all', ...SLOTS] as const;

	const tabs = $derived(ALL.map((s) => ({ id: s, name: t(`cosmetics.slot.${s}`), tint: TINTS[s], dot: s !== 'all' && !!wardrobe.wearing[s] })));

	function jump(s: Slot | 'all', top: number) {
		const key = `cosmetics:${s}`;
		skinUi.scroll[key] = Math.max(skinUi.scroll[key] ?? 0, top);
		skinUi.setSlot(s);
	}

	let pictures = $state<Record<string, string>>({});

	$effect(() => {
		const skin = url;
		const model = variant;
		const shelf = wardrobe.items;
		let alive = true;
		const put = (key: string, shot: Promise<string>) =>
			shot
				.then((src) => {
					if (alive) pictures[key] = src;
				})
				.catch(() => undefined);
		void put('all', snapshot(skin, model));
		for (const s of SLOTS) {
			const first = shelf.find((item) => item.id === FACES[s]) ?? shelf.find((item) => item.slot === s);
			if (first) void put(s, emblem(skin, model, first));
		}
		return () => {
			alive = false;
		};
	});
</script>

<div class="frame">
	<div class="slots" role="group" aria-label={t('cosmetics.title')}>
		{#each ALL as s (s)}
			<button type="button" class="slot" class:slot--active={skinUi.slot === s} style:--tint={TINTS[s]} aria-pressed={skinUi.slot === s} onclick={() => skinUi.setSlot(s)}>
				<span class="slot__pic">
					{#if pictures[s]}<img src={pictures[s]} alt="" draggable="false" />{/if}
					{#if s !== 'all' && wardrobe.wearing[s]}<span class="slot__dot" aria-hidden="true"></span>{/if}
					{#if news(s)}<span class="slot__new">{news(s)}</span>{/if}
				</span>
				<span class="slot__name">{t(`cosmetics.slot.${s}`)}</span>
			</button>
		{/each}
	</div>
</div>

<PinnedTabs {tabs} active={skinUi.slot} label={t('cosmetics.title')} gap={18} onpick={jump}>
	{#snippet picture(s)}
		{#if pictures[s]}<img src={pictures[s]} alt="" draggable="false" />{/if}
	{/snippet}
</PinnedTabs>

<style>
	.frame {
		container-type: inline-size;
		padding: 4px 0 6px;
	}

	.slots {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 8px;
		padding: 4px 6px 0;
	}

	@container (min-width: 700px) {
		.slots {
			grid-template-columns: repeat(8, minmax(0, 1fr));
		}
	}

	.slot {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 4px;
		min-width: 0;
		padding: 6px 4px 7px;
		border: 0;
		border-radius: var(--ui-radius-lg);
		background: linear-gradient(180deg, color-mix(in srgb, var(--tint) 38%, var(--ui-surface)), color-mix(in srgb, var(--tint) 14%, var(--ui-surface)));
		box-shadow: var(--ui-glass);
		color: var(--ui-text);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease,
			transform 0.2s cubic-bezier(0.2, 0.8, 0.2, 1);
	}

	.slot:hover {
		background: linear-gradient(180deg, color-mix(in srgb, var(--tint) 52%, var(--ui-surface)), color-mix(in srgb, var(--tint) 24%, var(--ui-surface)));
		color: var(--ui-text-strong);
		transform: translateY(-2px);
	}

	.slot:focus-visible {
		outline: 2px solid var(--ui-accent);
		outline-offset: 2px;
	}

	.slot--active,
	.slot--active:hover {
		background: linear-gradient(180deg, color-mix(in srgb, var(--tint) 62%, var(--ui-surface)), color-mix(in srgb, var(--tint) 34%, var(--ui-surface)));
		box-shadow: inset 0 0 0 2px var(--tint), 0 4px 14px -4px var(--tint);
		color: var(--ui-text-strong);
	}

	.slot__pic {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 100%;
		height: 54px;
	}

	.slot__pic img {
		width: 100%;
		height: 100%;
		object-fit: contain;
		pointer-events: none;
	}

	.slot__dot {
		position: absolute;
		top: 0;
		right: 4px;
		width: 11px;
		height: 11px;
		border-radius: 50%;
		background: var(--ui-accent);
		box-shadow: 0 0 0 2px var(--ui-surface);
	}

	.slot__new {
		position: absolute;
		top: -2px;
		left: 2px;
		min-width: 18px;
		padding: 1px 5px;
		border-radius: 999px;
		background: var(--tint);
		box-shadow: 0 0 0 2px var(--ui-surface);
		color: #fff;
		font-size: 11px;
		font-weight: 800;
		line-height: 16px;
		text-align: center;
	}

	.slot__name {
		max-width: 100%;
		overflow: hidden;
		text-align: center;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	@media (prefers-reduced-motion: reduce) {
		.slot:hover {
			transform: none;
		}
	}
</style>
