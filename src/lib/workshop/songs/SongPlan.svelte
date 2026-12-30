<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { Song } from '#lib/music/songs.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { FLOOR, HUB, machineOf, needsOf, pieceOf, type Part, type Side } from './machine.ts';
	import { tileOf } from './tiles.ts';

	let { song }: { song: Song } = $props();

	const TURN: Record<Side, number> = { left: 0, ahead: 90, right: 180, back: 270 };
	const LAYERS = ['0', '1', '2'] as const;

	let layer = $state<(typeof LAYERS)[number]>('1');

	const machine = $derived(machineOf(song));
	const needs = $derived(needsOf(machine));
	const wide = $derived(machine.to[0] - machine.from[0] + 1);
	const deep = $derived(machine.to[1] - machine.from[1] + 1);
	const shown = $derived(machine.puts.filter((p) => p.y === Number(layer)));

	const nameOf = (id: string) => t(`songs.block.${id === FLOOR || id === HUB ? 'smooth_stone' : id}`);
	const turnOf = (part: Part) => (part.kind === 'repeater' || part.kind === 'gate' ? TURN[part.to] : 0);
	const signOf = (part: Part) => (part.kind === 'note' ? part.click : part.kind === 'repeater' ? part.delay : '');
</script>

<p class="lead">{t('songs.plan.lead')}</p>
<Segments items={LAYERS.map((id) => ({ id, label: t(`songs.plan.layer${id}`) }))} value={layer} label={t('songs.plan.layers')} onpick={(id) => (layer = id)} />
<div class="sheet">
	<div class="map" style:--wide={wide} style:--deep={deep} style:--floor={tileOf(FLOOR)}>
		{#each shown as { x, z, part } (`${x},${z}`)}
			<span class="cell" use:tip={{ text: nameOf(pieceOf(part)), side: 'top' }} style:grid-column={x - machine.from[0] + 1} style:grid-row={z - machine.from[1] + 1}>
				<i style:background-image={tileOf(pieceOf(part))} style:transform="rotate({turnOf(part)}deg)"></i>
				{#if signOf(part) !== ''}<b>{signOf(part)}</b>{/if}
			</span>
		{/each}
	</div>
</div>
<ul class="facts">
	<li>{t('songs.plan.notes')}</li>
	<li>{t('songs.plan.repeaters')}</li>
	<li>{t('songs.plan.run')}</li>
</ul>
<h3>{t('songs.plan.needs')}</h3>
<ul class="needs">
	{#each needs as [id, count] (id)}
		<li><i style:background-image={tileOf(id)}></i><span>{nameOf(id)}</span><b>{count}</b></li>
	{/each}
</ul>

<style>
	.lead,
	.facts {
		margin: 0 0 13px;
		color: var(--ui-text-soft);
		font-size: 14px;
		line-height: 1.5;
	}

	.sheet {
		margin: 13px 0;
		overflow: auto hidden;
		padding: 12px;
		border-radius: 13px;
		background: #3a4152;
	}

	.map {
		display: grid;
		grid-template-columns: repeat(var(--wide), 24px);
		grid-template-rows: repeat(var(--deep), 24px);
		width: max-content;
		background: var(--floor) 0 0 / 24px 24px;
		image-rendering: pixelated;
	}

	.cell {
		position: relative;
	}

	i {
		display: block;
		width: 24px;
		height: 24px;
		background-size: 100% 100%;
	}

	.cell b {
		position: absolute;
		inset: 0;
		color: #ffffff;
		font-size: 12px;
		line-height: 24px;
		text-align: center;
		text-shadow: 1px 1px 0 #000000, -1px 0 0 #000000, 0 -1px 0 #000000;
	}

	.facts {
		display: grid;
		gap: 7px;
		padding-left: 20px;
	}

	h3 {
		margin: 18px 0 10px;
		color: var(--ui-text-strong);
		font: 800 15px/1.3 var(--ui-head);
	}

	.needs {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
		gap: 7px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.needs li {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 7px 11px 7px 8px;
		border-radius: 11px;
		background: var(--ui-field);
		color: var(--ui-text);
		font-size: 13px;
	}

	.needs i {
		flex-shrink: 0;
		border-radius: 4px;
	}

	.needs span {
		flex: 1;
	}
</style>
