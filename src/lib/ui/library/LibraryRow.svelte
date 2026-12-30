<script lang="ts">
	import LockSticker from '#lib/ui/instance/LockSticker.svelte';
	import { iconFor } from './spareIcon.svelte.ts';
	import { Boxes, Play, Star } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { InstanceCategoryDto, InstanceListRowDto } from '#lib/packages/instances/index.ts';
	import { describeVersion, displayName, formatLastPlayed, formatPlayTime } from '#lib/ui/home/describe.ts';
	import InstanceCategoryChip from '#lib/ui/instance/InstanceCategoryChip.svelte';
	import TroubleMark from '#lib/ui/trouble/TroubleMark.svelte';
	import LibraryRowMenu from './LibraryRowMenu.svelte';
	import Checkbox from '#lib/ui/Checkbox.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { keptBy } from './keptRow.ts';
	import type { LibraryPick } from './LibraryPick.svelte.ts';
	import type { LibraryRowActions } from './libraryRowActions.ts';

	let {
		row,
		rowCategories,
		categories,
		busy,
		tile,
		pick,
		actions
	}: {
		row: InstanceListRowDto;
		rowCategories: readonly InstanceCategoryDto[];
		categories: readonly InstanceCategoryDto[];
		busy: boolean;
		tile: boolean;
		pick: LibraryPick;
		actions: LibraryRowActions;
	} = $props();

	const kept = $derived(keptBy(row));
	let anchor = $state<HTMLLIElement>();
	const kindText = $derived(
		row.kind === 'primary' ? describeVersion(row.sourceVersionId) : `${t('instances.copy')} · ${describeVersion(row.sourceVersionId)}`
	);
	const playText = $derived(
		formatLastPlayed(row.lastPlayed) + (row.totalSeconds > 60 ? ` · ${t('common.totalTime', { time: formatPlayTime(row.totalSeconds) })}` : '')
	);
	const meta = $derived(`${kindText} · ${playText}`);
</script>

<li class="row" class:row--tile={tile} class:row--picked={pick.on && pick.has(row)} class:row--kept={pick.on && kept} bind:this={anchor}>
	{#if pick.on}
		<span class="row__pick" use:tip={{ text: kept ? t(`library.pick.kept.${kept}`) : '', side: 'top' }}>
			<Checkbox checked={pick.has(row)} disabled={!!kept} onchange={() => pick.toggle(row)}><span class="row__pick-name">{displayName(row)}</span></Checkbox>
		</span>
	{/if}
	<button type="button" class="row__open" onclick={() => (pick.on ? pick.toggle(row) : actions.open(row))}>
		<LockSticker locked={!!row.locked} size={tile ? 20 : 17}>
			<span class="row__icon" aria-hidden="true">
				{#if iconFor(row)}<img src={iconFor(row)} alt="" width="40" height="40" />{:else}<Boxes size={20} strokeWidth={1.7} />{/if}
			</span>
		</LockSticker>
		<div class="row__info">
			<div class="row__name">{displayName(row)}</div>
			{#if tile}
				<div class="row__meta">{kindText}</div>
				<div class="row__meta">{playText}</div>
			{:else}
				<div class="row__meta">{meta}</div>
			{/if}
			{#if rowCategories.length > 0}
				<div class="row__cats">
					{#each rowCategories as cat (cat.categoryId)}
						<InstanceCategoryChip label={cat.label} emoji={cat.emoji} />
					{/each}
				</div>
			{/if}
		</div>
	</button>
	<TroubleMark rowId={row.rowId} />
	<button
		type="button"
		class="ui-icon-btn star"
		class:star--on={row.isFavorite}
		aria-label={row.isFavorite ? t('instances.unfavorite') : t('instances.favorite')}
		aria-pressed={row.isFavorite}
		onclick={() => actions.toggleFavorite(row)}
	>
		<Star size={16} fill={row.isFavorite ? 'currentColor' : 'none'} />
	</button>
	<LibraryRowMenu {row} {categories} {actions} {anchor} />
	<button type="button" class="ui-btn ui-btn--accent row__play" disabled={busy} onclick={() => actions.play(row)}>
		<Play size={15} /> {t('common.play')}
	</button>
</li>

<style>
	.row {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 60px;
		padding: 8px 10px 8px 12px;
		border-radius: 9px;
		transition: background-color 0.15s ease;
	}

	.row:hover {
		background: var(--ui-surface-hover);
	}

	.row--picked,
	.row--picked:hover {
		background: color-mix(in srgb, var(--ui-accent) 16%, transparent);
	}

	.row--kept .row__open {
		opacity: 0.55;
		cursor: default;
	}

	.row__pick {
		display: inline-flex;
		flex-shrink: 0;
	}

	.row--tile .row__pick {
		position: absolute;
		top: 10px;
		left: 10px;
		z-index: 1;
	}

	.row__pick-name {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
	}

	.row__open {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 12px;
		min-width: 0;
		padding: 0;
		border: 0;
		background: transparent;
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;
	}

	.row__open:focus,
	.row__open:focus-visible {
		outline: none;
	}

	.row__open:hover .row__name {
		color: var(--ui-accent);
	}

	.row__icon img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.row__icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		flex-shrink: 0;
		overflow: hidden;
		border-radius: 11px;
		background: var(--ui-pixel-card);
		color: var(--ui-accent);
		border: 2px solid var(--ui-ink);
		box-shadow: var(--icon-x, 3px) 3px 0 var(--ui-ink);
		transform: rotate(var(--icon-tilt, -3deg));
		transition: transform 0.25s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.row:nth-child(4n + 1) .row__icon {
		--icon-tilt: -4deg;
		--icon-x: 3px;
	}

	.row:nth-child(4n + 2) .row__icon {
		--icon-tilt: 3deg;
		--icon-x: -3px;
	}

	.row:nth-child(4n + 3) .row__icon {
		--icon-tilt: -1.5deg;
		--icon-x: 2px;
	}

	.row:nth-child(4n) .row__icon {
		--icon-tilt: 5deg;
		--icon-x: -2px;
	}

	.row:hover .row__icon {
		transform: rotate(calc(var(--icon-tilt) * -1)) scale(1.06);
	}

	:global(:root.ui-straight) .row__icon {
		transform: none;
	}

	.row__info {
		flex: 1;
		min-width: 0;
	}

	.row__name {
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 500;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.row__meta {
		margin-top: 2px;
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.row__cats {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
		margin-top: 5px;
	}

	.star--on {
		color: var(--ui-pixel-fg);
	}

	.row__play {
		padding: 7px 14px;
	}

	.row--tile {
		position: relative;
		flex-direction: column;
		align-items: stretch;
		gap: 10px;
		padding: 16px 10px 10px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.row--tile:hover {
		background: var(--ui-surface-hover);
	}

	.row--tile .row__open {
		flex-direction: column;
		gap: 10px;
		text-align: center;
	}

	.row--tile .row__icon {
		width: 64px;
		height: 64px;
		border-radius: 16px;
	}

	.row--tile .row__info {
		width: 100%;
	}

	.row--tile .row__meta {
		white-space: normal;
		overflow-wrap: anywhere;
	}

	.row--tile .row__cats {
		justify-content: center;
	}

	.row--tile .star {
		position: absolute;
		top: 6px;
		left: 6px;
	}

	.row--tile > :global(.menu) {
		position: absolute;
		top: 6px;
		right: 6px;
	}

	.row--tile .star:not(.star--on),
	.row--tile > :global(.menu) {
		opacity: 0;
		transition: opacity 0.15s ease;
	}

	.row--tile:hover .star,
	.row--tile:focus-within .star,
	.row--tile:hover > :global(.menu),
	.row--tile:focus-within > :global(.menu) {
		opacity: 1;
	}

	.row--tile:nth-child(5n + 1) .row__play {
		--tilt: -2.2deg;
	}

	.row--tile:nth-child(5n + 2) .row__play {
		--tilt: 1.6deg;
	}

	.row--tile:nth-child(5n + 3) .row__play {
		--tilt: -0.6deg;
	}

	.row--tile:nth-child(5n + 4) .row__play {
		--tilt: 2.4deg;
	}

	.row--tile:nth-child(5n + 5) .row__play {
		--tilt: -1.4deg;
	}

	.row--tile .row__play {
		justify-content: center;
		margin: 0 3px 3px 0;
	}
</style>
