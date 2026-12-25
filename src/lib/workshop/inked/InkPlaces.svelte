<script lang="ts">
	import { MessageSquare, Server, Signpost, Swords, Puzzle } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { PLACES, type InkStudio } from './studio.svelte.ts';

	let { studio }: { studio: InkStudio } = $props();

	const ICONS = { chat: MessageSquare, sign: Signpost, item: Swords, server: Puzzle, motd: Server };
</script>

<section class="places">
	<h2 id="ink-where">{t('ink.where')}</h2>
	<div class="list" role="radiogroup" aria-labelledby="ink-where">
		{#each PLACES as id (id)}
			{@const Icon = ICONS[id]}
			<button type="button" class="place" class:place--on={studio.place === id} role="radio" aria-checked={studio.place === id} onclick={() => studio.go(id)}>
				<Icon size={19} />
				<span><b>{t(`ink.place.${id}`)}</b><small>{t(`ink.place.${id}.about`)}</small></span>
			</button>
			{#if id === 'item' && studio.place === 'item' && !studio.unnamed}
				<div class="items" role="group" aria-label={t('ink.item')}>
					{#each studio.kit?.items ?? [] as item (item.id)}
						<button type="button" class="item" class:item--on={studio.item?.id === item.id} aria-label={item.name} aria-pressed={studio.item?.id === item.id} use:tip={{ text: item.name, side: 'top' }} onclick={() => ((studio.itemId = item.id), studio.keepDesk())}>
							<img src={item.art} alt="" />
						</button>
					{/each}
				</div>
			{/if}
		{/each}
	</div>
</section>

<style>
	.places {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		overflow: hidden auto;
		padding: 14px;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	h2 {
		margin: 0 2px;
		color: var(--ui-text-strong);
		font: 800 16px/1.3 var(--ui-head);
	}

	.list {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 9px;
	}

	.place {
		display: flex;
		align-items: flex-start;
		gap: 11px;
		padding: 11px 12px;
		border: 0;
		border-radius: 12px;
		background: var(--ui-field);
		color: var(--ui-text);
		font: inherit;
		text-align: left;
		cursor: pointer;
		transition: transform 0.18s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.place :global(svg) {
		flex-shrink: 0;
		margin-top: 1px;
	}

	.place:hover {
		transform: translateX(3px);
	}

	.place--on {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		transform: rotate(-1deg);
	}

	b,
	small {
		display: block;
		overflow-wrap: anywhere;
	}

	b {
		font-size: 14px;
		line-height: 1.3;
	}

	small {
		margin-top: 3px;
		font-size: 12px;
		line-height: 1.35;
		opacity: 0.82;
	}

	.items {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		gap: 7px;
		padding: 2px;
	}

	.item {
		display: flex;
		align-items: center;
		justify-content: center;
		aspect-ratio: 1;
		padding: 0;
		border: 0;
		border-radius: 9px;
		background: var(--ui-field);
		cursor: pointer;
	}

	.item img {
		width: 60%;
		image-rendering: pixelated;
	}

	.item:hover,
	.item--on {
		box-shadow: 0 0 0 2.5px var(--ui-accent);
	}

	@media (max-width: 1140px) {
		.places {
			padding: 10px;
		}

		.place {
			gap: 9px;
			padding: 10px;
		}
	}
</style>
