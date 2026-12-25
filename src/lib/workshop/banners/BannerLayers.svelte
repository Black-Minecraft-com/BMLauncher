<script lang="ts">
	import { flip } from 'svelte/animate';
	import { GripVertical, Plus, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import BannerTile from './BannerTile.svelte';
	import { LOOM_LAYERS, moved } from './design.ts';
	import { dyeLight, paperFor } from './dyes.ts';
	import { dyeName, layerName } from './loom.ts';
	import type { BannerStudio } from './studio.svelte.ts';

	let { studio }: { studio: BannerStudio } = $props();

	let drag = $state<{ from: number; to: number } | null>(null);
	const rows = new Map<number, HTMLElement>();

	const layers = $derived(studio.design.layers);
	const list = $derived.by(() => {
		const items = layers.map((layer, at) => ({ layer, at }));
		return (drag ? moved(items, drag.from, drag.to) : items).toReversed();
	});
	const paper = (color: string) => paperFor(color, dyeLight(color) > 150 ? 'gray' : 'white');
	const many = $derived(layers.length > LOOM_LAYERS);

	function row(node: HTMLElement, at: number) {
		rows.set(at, node);
		let mine = at;
		return {
			update: (next: number) => {
				if (rows.get(mine) === node) rows.delete(mine);
				mine = next;
				rows.set(mine, node);
			},
			destroy: () => {
				if (rows.get(mine) === node) rows.delete(mine);
			}
		};
	}

	function grab(e: PointerEvent, at: number) {
		if (e.button !== 0) return;
		e.preventDefault();
		drag = { from: at, to: at };
	}

	function pull(e: PointerEvent) {
		if (!drag) return;
		const others = list.filter((x) => x.at !== drag!.from);
		const above = others.filter((x) => {
			const r = rows.get(x.at)?.getBoundingClientRect();
			return r && r.top + r.height / 2 < e.clientY;
		}).length;
		const to = layers.length - 1 - above;
		if (to !== drag.to) drag = { ...drag, to };
	}

	function drop() {
		if (!drag) return;
		const { from, to } = drag;
		drag = null;
		studio.move(from, to);
	}

	function nudge(e: KeyboardEvent, at: number) {
		const step = e.key === 'ArrowUp' ? 1 : e.key === 'ArrowDown' ? -1 : 0;
		if (!step) return;
		e.preventDefault();
		studio.move(at, at + step);
	}
</script>

<svelte:window onpointermove={pull} onpointerup={drop} onpointercancel={() => (drag = null)} onblur={() => (drag = null)} />

{#if studio.kit && studio.cloths}
	{@const { kit, cloths } = studio}
	<section class="layers" class:layers--drag={!!drag} aria-label={t('banners.layers')}>
		<header class="head">
			<h2>{t('banners.layers')}</h2>
			<span class="count" class:count--many={many} use:tip={{ text: t(many ? 'banners.countMany' : 'banners.countTip'), side: 'bottom' }}>{layers.length} / {LOOM_LAYERS}</span>
		</header>
		<div class="list">
			{#each list as { layer, at } (at)}
				<div class="row" class:row--on={studio.picked === at} class:row--lifted={drag?.from === at} class:row--lost={!studio.known.has(layer.pattern)} use:row={at} animate:flip={{ duration: 180 }}>
					<button type="button" class="grip" aria-label={t('banners.drag')} use:tip={{ text: drag ? '' : t('banners.drag'), side: 'right' }} onpointerdown={(e) => grab(e, at)} onkeydown={(e) => nudge(e, at)}><GripVertical size={16} /></button>
					<button type="button" class="pick" aria-pressed={studio.picked === at} onclick={() => studio.pick(at)}>
						<span class="mini"><BannerTile {cloths} design={{ base: paper(layer.color), layers: [layer] }} /></span>
						<span class="name">{layerName(kit, layer.pattern, layer.color)}</span>
					</button>
					<button type="button" class="bin" aria-label={t('banners.remove')} use:tip={{ text: t('banners.remove'), side: 'right' }} onclick={() => studio.remove(at)}><Trash2 size={15} /></button>
				</div>
			{:else}
				<p class="empty"><Plus size={16} />{t('banners.noLayers')}</p>
			{/each}
		</div>
		<div class="row row--base" class:row--on={studio.picked === -1}>
			<button type="button" class="pick" aria-pressed={studio.picked === -1} onclick={() => studio.pick(-1)}>
				<span class="mini"><BannerTile {cloths} design={{ base: studio.design.base, layers: [] }} /></span>
				<span class="name"><b>{t('banners.base')}</b>{dyeName(kit, studio.design.base)}</span>
			</button>
		</div>
	</section>
{/if}

<style>
	.layers {
		display: flex;
		flex-direction: column;
		gap: 10px;
		min-height: 0;
		padding: 14px 12px;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.layers--drag {
		cursor: grabbing;
	}

	.head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0 4px;
	}

	h2 {
		margin: 0;
		color: var(--ui-text-strong);
		font: 800 17px/1.3 var(--ui-head);
	}

	.count {
		padding: 3px 9px;
		border-radius: 8px;
		background: var(--ui-chip);
		color: var(--ui-text-soft);
		font-size: 13px;
		font-weight: 700;
	}

	.count--many {
		background: #f7d25a;
		color: #1a0b13;
	}

	.list {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 7px;
		min-height: 0;
		overflow: hidden auto;
		padding: 2px;
	}

	.row {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		border-radius: 12px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	.row--on {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	.row--lifted {
		z-index: 2;
		box-shadow: var(--ui-sticker-small);
		opacity: 0.9;
	}

	.row--lost .name {
		color: var(--ui-danger);
	}

	.row--base {
		margin: 0 2px;
		padding-left: 10px;
	}

	.grip,
	.bin {
		display: flex;
		align-items: center;
		align-self: stretch;
		justify-content: center;
		width: 26px;
		flex-shrink: 0;
		padding: 0;
		border: 0;
		background: none;
		color: var(--ui-text-muted);
	}

	.grip {
		cursor: grab;
		touch-action: none;
	}

	.layers--drag .grip {
		cursor: grabbing;
	}

	.bin {
		width: 30px;
		cursor: pointer;
	}

	.grip:hover {
		color: var(--ui-text-strong);
	}

	.bin:hover {
		color: var(--ui-danger);
	}

	.pick {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 10px;
		min-width: 0;
		padding: 7px 0;
		border: 0;
		background: none;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		line-height: 1.3;
		text-align: left;
		cursor: pointer;
	}

	.mini {
		width: 21px;
		flex-shrink: 0;
		overflow: hidden;
		border-radius: 3px;
		box-shadow: 0 0 0 1.5px rgb(127 127 127 / 0.45);
	}

	.name {
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.name b {
		display: block;
		color: var(--ui-text-strong);
	}

	@media (max-width: 1140px) {
		.layers {
			padding: 12px 8px;
		}

		.grip {
			width: 20px;
		}

		.bin {
			width: 24px;
		}

		.pick {
			gap: 7px;
			font-size: 12px;
		}
	}

	.empty {
		display: flex;
		align-items: center;
		gap: 9px;
		margin: 0;
		padding: 16px 12px;
		border: 2px dashed var(--ui-line);
		border-radius: 12px;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.4;
	}

	.empty :global(svg) {
		flex-shrink: 0;
	}
</style>
