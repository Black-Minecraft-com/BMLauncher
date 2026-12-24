<script lang="ts">
	import { Boxes, Pin, Play, Star } from '@lucide/svelte';
	import { iconFor } from '../../library/spareIcon.svelte.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { appHref } from '#lib/navigateApp.ts';
	import FoldTitle from '../../FoldTitle.svelte';
	import LockSticker from '../../instance/LockSticker.svelte';
	import { library } from '../../library.svelte.ts';
	import { libraryFold } from '../../library/libraryFold.svelte.ts';
	import { byGame, listLook } from '../../listLook.svelte.ts';
	import ListLookToggle from '../../ListLookToggle.svelte';
	import TroubleMark from '../../trouble/TroubleMark.svelte';
	import { tip } from '../../tooltip.ts';
	import { describeVersion, displayName, formatLastPlayed, splitVersionId } from '../describe.ts';
	import type { HomeScreenState } from './homeScreen.svelte.ts';

	let { home }: { home: HomeScreenState } = $props();

	const RECENT_LIMIT = 6;

	const recentRows = $derived(library.recent.filter((r) => r.rowId !== home.hero.row?.rowId).slice(0, RECENT_LIMIT));
	const look = listLook('home-recent');
	const recentGroups = $derived(byGame(recentRows, (row) => splitVersionId(row.sourceVersionId).game));
</script>

{#snippet recentItem(row: (typeof recentRows)[number], i: number)}
	<li class="item" style:animation-delay={`${i * 35}ms`}>
		<a
			class="item__link"
			href={appHref(`/instances/browse?row=${encodeURIComponent(row.rowId)}&label=${encodeURIComponent(displayName(row))}`)}
		>
			<LockSticker locked={!!row.locked} size={17}>
				{#if iconFor(row)}
					<img class="item__icon" src={iconFor(row)} alt="" width="44" height="44" />
				{:else}
					<span class="item__icon item__icon--empty"><Boxes size={20} strokeWidth={1.7} /></span>
				{/if}
			</LockSticker>
			<span class="item__info">
				<span class="item__name">
					{displayName(row)}
					{#if row.isFavorite}<Star size={13} class="item__star" />{/if}
				</span>
				<span class="item__meta">{describeVersion(row.sourceVersionId)} · {formatLastPlayed(row.lastPlayed)}</span>
			</span>
		</a>
		<TroubleMark rowId={row.rowId} />
		<a
			class="ui-icon-btn item__main"
			href={appHref(`/?row=${encodeURIComponent(row.rowId)}`)}
			aria-label={t('home.makeMain')}
			use:tip={{ text: t('home.makeMain'), side: 'top' }}
		>
			<Pin size={16} />
		</a>
		<button type="button" class="ui-btn ui-btn--accent item__play" disabled={home.busy} onclick={() => home.playRecent(row)}>
			<Play size={15} /> {t('common.play')}
		</button>
	</li>
{/snippet}

{#if recentRows.length > 0}
	<section class="recent">
		<div class="recent__head">
			<h2><FoldTitle key="home:recent" label={t('home.recent')} place="Главная" /></h2>
			<span class="recent__tools">
				<ListLookToggle {look} />
				<a href={appHref('/instances')}>{t('home.allInstances')}</a>
			</span>
		</div>
		{#if !libraryFold.isFolded('home:recent')}
		{#if look.grouped}
			{#each recentGroups as group (group.game)}
				<div class="recent__group">
					<h3 class="recent__version">{group.game}</h3>
					<ul class="recent__list" class:recent__list--tiles={look.view === 'tiles'}>
						{#each group.rows as row, i (row.rowId)}{@render recentItem(row, i)}{/each}
					</ul>
				</div>
			{/each}
		{:else}
			<ul class="recent__list" class:recent__list--tiles={look.view === 'tiles'}>
				{#each recentRows as row, i (row.rowId)}{@render recentItem(row, i)}{/each}
			</ul>
		{/if}
		{/if}
	</section>
{/if}

<style>
	.recent__head {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		margin-bottom: 10px;
	}

	.recent__head h2 {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 18px;
		font-weight: 700;
	}

	.recent__tools {
		display: inline-flex;
		align-items: center;
		gap: 14px;
	}

	.recent .recent__list--tiles {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
		gap: 10px;
	}

	.recent .recent__list--tiles .item {
		position: relative;
		flex-direction: column;
		align-items: stretch;
		gap: 10px;
		padding: 16px 12px 12px;
	}

	.recent .recent__list--tiles .item__link {
		flex-direction: column;
		gap: 10px;
		text-align: center;
	}

	.recent .recent__list--tiles .item__icon {
		width: 64px;
		height: 64px;
		border-radius: 16px;
	}

	.recent .recent__list--tiles .item__info {
		align-items: center;
		width: 100%;
	}

	.recent .recent__list--tiles .item__name {
		max-width: 100%;
	}

	.recent .recent__list--tiles .item__meta {
		overflow: hidden;
		max-width: 100%;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.recent .recent__list--tiles .item__main {
		position: absolute;
		top: 6px;
		right: 6px;
		opacity: 0;
		transition: opacity 0.15s ease;
	}

	.recent .recent__list--tiles .item:hover .item__main,
	.recent .recent__list--tiles .item:focus-within .item__main {
		opacity: 1;
	}

	.recent .recent__list--tiles .item:nth-child(5n + 1) .item__play {
		--tilt: -2.2deg;
	}

	.recent .recent__list--tiles .item:nth-child(5n + 2) .item__play {
		--tilt: 1.6deg;
	}

	.recent .recent__list--tiles .item:nth-child(5n + 3) .item__play {
		--tilt: -0.6deg;
	}

	.recent .recent__list--tiles .item:nth-child(5n + 4) .item__play {
		--tilt: 2.4deg;
	}

	.recent .recent__list--tiles .item:nth-child(5n + 5) .item__play {
		--tilt: -1.4deg;
	}

	.recent .recent__list--tiles .item__play {
		justify-content: center;
		margin: 0 3px 3px 0;
	}

	.recent__head a {
		color: var(--ui-text-muted);
		font-size: 13px;
		text-decoration: none;
	}

	.recent__head a:hover {
		color: var(--ui-accent);
	}

	.recent__list {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.item {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 10px 12px;
		border-radius: 16px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		animation: item-in 0.25s ease both;
		transition: background-color 0.15s ease;
	}

	.item:hover {
		background: var(--ui-surface-hover);
	}

	.item__link {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 12px;
		min-width: 0;
		color: inherit;
		text-decoration: none;
	}

	.item__icon {
		width: 44px;
		height: 44px;
		flex-shrink: 0;
		border-radius: 12px;
		object-fit: cover;
		border: 2px solid var(--ui-ink);
		box-shadow: var(--icon-x, 3px) 3px 0 var(--ui-ink);
		transform: rotate(var(--icon-tilt, -3deg));
		transition: transform 0.25s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.item__icon--empty {
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--ui-pixel-card);
		color: var(--ui-accent);
	}

	.item:nth-child(4n + 1) .item__icon {
		--icon-tilt: -4deg;
		--icon-x: 3px;
	}

	.item:nth-child(4n + 2) .item__icon {
		--icon-tilt: 3deg;
		--icon-x: -3px;
	}

	.item:nth-child(4n + 3) .item__icon {
		--icon-tilt: -1.5deg;
		--icon-x: 2px;
	}

	.item:nth-child(4n) .item__icon {
		--icon-tilt: 5deg;
		--icon-x: -2px;
	}

	.item:hover .item__icon {
		transform: rotate(calc(var(--icon-tilt) * -1)) scale(1.06);
	}

	:global(:root.ui-straight) .item__icon {
		transform: none;
	}

	.item__info {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}

	.item__name {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
		text-overflow: ellipsis;
		white-space: nowrap;
		transition: color 0.12s ease;
	}

	.item__link:hover .item__name {
		color: var(--ui-accent);
	}

	.item :global(.item__star) {
		flex-shrink: 0;
		color: var(--ui-pixel-fg);
	}

	.item__meta {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.item__main {
		flex-shrink: 0;
		color: var(--ui-text-muted);
	}

	.item__play {
		margin-right: 3px;
		padding: 8px 16px;
		font-weight: 700;
	}

	@keyframes item-in {
		from {
			opacity: 0;
			transform: translateY(6px);
		}
		to {
			opacity: 1;
			transform: none;
		}
	}
</style>
