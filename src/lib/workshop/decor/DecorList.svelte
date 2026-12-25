<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { flatTotem, skinSheet } from './canvas.ts';
	import type { DecorStudio } from './studio.svelte.ts';

	let { studio }: { studio: DecorStudio } = $props();

	let face = $state<string | null>(null);

	$effect(() => {
		const { kit, suit, work } = studio;
		const { url, variant } = suit;
		let alive = true;
		if (work.totem.look === 'game') face = kit?.totem ?? null;
		else
			void skinSheet(url).then(
				(skin) => alive && (face = flatTotem(skin, variant === 'slim').toDataURL()),
				() => alive && (face = kit?.totem ?? null)
			);
		return () => {
			alive = false;
		};
	});

	const groups = $derived.by(() => {
		const { kit, changed } = studio;
		const sizes = Map.groupBy(kit?.paintings ?? [], (p) => t('decor.size', { wide: p.wide, high: p.high }));
		return [...(changed.length ? [{ title: t('gear.mine'), list: changed }] : []), ...[...sizes].map(([title, list]) => ({ title, list }))];
	});
</script>

<div class="list">
	<button type="button" class="totem" class:on={!studio.painting} aria-pressed={!studio.painting} onclick={() => (studio.picked = null)}>
		{#if face}<img src={face} alt="" width="48" height="48" draggable="false" />{/if}
		<span>{t('decor.totem')}</span>
	</button>
	<div class="scroll">
		{#each groups as { title, list } (title)}
			<h2>{title}</h2>
			<div class="tiles">
				{#each list as one (one.id)}
					{@const mine = !!studio.work.pictures[one.id]}
					<button type="button" class="tile" class:on={studio.picked === one.id} class:mine aria-pressed={studio.picked === one.id} aria-label={one.name} use:tip={{ text: one.name, side: 'top' }} onclick={() => (studio.picked = one.id)}>
						<img src={studio.artOf(one)} alt="" loading="lazy" draggable="false" style:aspect-ratio="{one.wide} / {one.high}" style:width={one.wide >= one.high ? '100%' : 'auto'} style:height={one.wide >= one.high ? 'auto' : '100%'} />
					</button>
				{/each}
			</div>
		{/each}
	</div>
</div>

<style>
	.list {
		display: flex;
		flex-direction: column;
		gap: 10px;
		min-width: 0;
		min-height: 0;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.totem {
		display: flex;
		align-items: center;
		gap: 12px;
		flex-shrink: 0;
		padding: 8px 12px;
		border: 0;
		border-radius: 13px;
		background: var(--ui-field);
		color: var(--ui-text-strong);
		font: 800 15px/1.3 var(--ui-head);
		text-align: left;
		cursor: pointer;
	}

	img {
		display: block;
		image-rendering: pixelated;
	}

	.scroll {
		flex: 1;
		min-height: 0;
		overflow: hidden auto;
		padding: 3px;
	}

	h2 {
		margin: 12px 0 7px;
		color: var(--ui-text-soft);
		font: 700 13px/1.3 var(--ui-head);
	}

	h2:first-child {
		margin-top: 0;
	}

	.tiles {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 7px;
	}

	.tile {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		aspect-ratio: 1;
		min-width: 0;
		padding: 6px;
		border: 0;
		border-radius: 11px;
		background: var(--ui-field);
		cursor: pointer;
	}

	.totem:hover,
	.tile:hover {
		background: var(--ui-chip);
	}

	.on,
	.on:hover {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	.mine::after {
		content: '';
		position: absolute;
		top: 4px;
		right: 4px;
		width: 10px;
		height: 10px;
		border-radius: 3px;
		background: #73b454;
		box-shadow: 0 0 0 2px var(--ui-surface);
	}

	@media (max-width: 1140px) {
		.tiles {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
</style>
