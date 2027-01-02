<script lang="ts">
	const PIC_TILTS = [-3, 2.5, -1.5, 3.5, -2.5, 1.5, -4, 2];
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { Check, Clock, Download, Heart, Package } from '@lucide/svelte';
	import CategoryChip from './CategoryChip.svelte';
	import { tip } from '../tooltip';
	import { isCurseForgeId } from './catalogSource.svelte.ts';
	import { formatCount, relativeTime, type CardState, type FilterPick, type Hit } from './types';

	let {
		hit,
		state,
		index = 0,
		tile = false,
		onview,
		onfilter,
		oninstall,
		onbusy
	}: {
		hit: Hit;
		state: CardState;
		index?: number;
		tile?: boolean;
		onview?: () => void;
		onfilter?: (kind: FilterPick, id: string) => void;
		oninstall?: () => void;
		onbusy?: () => void;
	} = $props();

	function view(e: MouseEvent) {
		if (!onview || (e.target as HTMLElement).closest('button, a')) return;
		onview();
	}

	function viewKey(e: KeyboardEvent) {
		if (!onview || e.target !== e.currentTarget) return;
		if (e.key === 'Enter' || e.key === ' ') {
			e.preventDefault();
			onview();
		}
	}

	const chips = $derived([...new Set(hit.categories)].slice(0, tile ? 2 : 4));
</script>

{#snippet action()}
	{#if state === 'busy' && onbusy}
		<button type="button" class="mark mark--go" onclick={onbusy}><PixelRunner size={13} /> {t('common.installing')}</button>
	{:else if state === 'busy'}
		<span class="mark"><PixelRunner size={13} /> {t('common.installing')}</span>
	{:else if state === 'ready'}
		<span class="mark"><Check size={13} /> {t('card.inInstances')}</span>
	{:else if state === 'installed' || state === 'other'}
		<span class="mark"><Check size={13} /> {t('card.inPack')}</span>
	{/if}
	{#if oninstall && state === 'idle'}
		<button type="button" class="ui-btn" aria-label={`${t('common.install')}: ${hit.title}`} onclick={oninstall}><Download size={14} /> {t('common.install')}</button>
	{/if}
{/snippet}

{#if tile}
	<div
		class="tile"
		data-pad-project={onview ? hit.projectId : undefined}
		class:clickable={!!onview}
		style:animation-delay={`${Math.min(index, 12) * 30}ms`}
		role="button"
		tabindex="0"
		onclick={view}
		onkeydown={viewKey}
	>
		<div class="tile__preview">
			{#if hit.gallery}
				<img src={hit.gallery} alt="" loading="lazy" />
			{:else if hit.iconUrl}
				<img class="tile__preview-icon ui-pic" style:--tilt={`${PIC_TILTS[index % PIC_TILTS.length]}deg`} src={hit.iconUrl} alt="" loading="lazy" />
			{:else}
				<Package size={28} />
			{/if}
		</div>
		<div class="tile__body">
			<div class="tile__head">
				{#if hit.gallery && hit.iconUrl}<img class="tile__icon ui-pic ui-pic--small" style:--tilt={`${PIC_TILTS[(index + 3) % PIC_TILTS.length]}deg`} src={hit.iconUrl} alt="" width="32" height="32" loading="lazy" />{/if}
				<div class="tile__titles">
					<h3 class="title">{hit.title}</h3>
					<span class="author">{t('card.by', { author: hit.author })}</span>
				</div>
			</div>
			<p class="desc">{hit.description}</p>
			<div class="tile__foot">
				<span class="stat"><Download size={12} /> {formatCount(hit.downloads)}</span>
				<span class="tile__action">{@render action()}</span>
			</div>
		</div>
	</div>
{:else}
	<div
		class="card"
		data-pad-project={onview ? hit.projectId : undefined}
		class:clickable={!!onview}
		style:animation-delay={`${Math.min(index, 12) * 30}ms`}
		role="button"
		tabindex="0"
		onclick={view}
		onkeydown={viewKey}
	>
		{#if hit.iconUrl}
			<img class="card__icon ui-pic" style:--tilt={`${PIC_TILTS[index % PIC_TILTS.length]}deg`} src={hit.iconUrl} alt="" width="64" height="64" loading="lazy" />
		{:else}
			<span class="card__icon card__icon--empty ui-pic" style:--tilt={`${PIC_TILTS[index % PIC_TILTS.length]}deg`} aria-hidden="true"><Package size={26} /></span>
		{/if}
		<div class="card__main">
			<div class="card__titles">
				<h3 class="title">{hit.title}</h3>
				<span class="author">{t('card.by', { author: hit.author })}</span>
			</div>
			<p class="desc">{hit.description}</p>
			{#if chips.length > 0}
				<div class="chips">
					{#each chips as c (c)}<CategoryChip id={c} onpick={onfilter ? () => onfilter('category', c) : undefined} />{/each}
				</div>
			{/if}
		</div>
		<div class="card__side">
			<div class="stats">
				<span class="stat" use:tip={{ text: t('card.downloads'), side: 'top' }}><Download size={13} /> <strong>{formatCount(hit.downloads)}</strong></span>
				{#if !isCurseForgeId(hit.projectId)}<span class="stat" use:tip={{ text: t('card.follows'), side: 'top' }}><Heart size={13} /> <strong>{formatCount(hit.follows)}</strong></span>{/if}
				{#if hit.updated}<span class="stat stat--muted" use:tip={{ text: t('card.updated'), side: 'top' }}><Clock size={12} /> {relativeTime(hit.updated)}</span>{/if}
			</div>
			<div class="card__action">{@render action()}</div>
		</div>
	</div>
{/if}

<style>
	.mark--go {
		padding: 0;
		border: 0;
		background: none;
		font: inherit;
		cursor: pointer;
	}

	.clickable {
		cursor: pointer;
	}

	.clickable:focus,
	.clickable:focus-visible {
		outline: none;
	}

	.card,
	.tile {
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		animation: card-in 0.28s ease both;
		transition:
			background-color 0.15s ease,
			transform 0.15s ease;
	}

	.card:hover,
	.tile:hover {
		background: var(--ui-surface-hover);
	}

	.card {
		display: flex;
		align-items: flex-start;
		gap: 14px;
		padding: 14px;
	}

	.card__icon {
		width: 64px;
		height: 64px;
		flex-shrink: 0;
		border-radius: 12px;
		object-fit: cover;
	}

	.card__icon--empty {
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--ui-surface-hover);
		color: var(--ui-text-muted);
	}

	.card__main {
		flex: 1;
		min-width: 0;
	}

	.card__titles,
	.tile__titles {
		display: flex;
		align-items: baseline;
		gap: 8px;
		min-width: 0;
	}

	.title {
		margin: 0;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 16px;
		font-weight: 700;
		text-overflow: ellipsis;
		white-space: nowrap;
		transition: color 0.12s ease;
	}

	.card:hover .title,
	.tile:hover .title {
		color: var(--ui-accent);
	}

	.author {
		flex-shrink: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.desc {
		display: -webkit-box;
		margin: 4px 0 8px;
		overflow: hidden;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
	}

	.chips {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.card__side {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		justify-content: space-between;
		gap: 10px;
		align-self: stretch;
		min-width: 130px;
	}

	.stats {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 4px;
	}

	.stat {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.stat strong {
		color: var(--ui-text-strong);
		font-variant-numeric: tabular-nums;
	}

	.stat--muted {
		font-size: 11px;
	}

	.card__action,
	.tile__action {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.mark {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		color: var(--ui-accent);
		font-size: 12px;
		white-space: nowrap;
	}

	.tile {
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}

	.tile__preview {
		display: flex;
		align-items: center;
		justify-content: center;
		aspect-ratio: 16 / 9;
		overflow: hidden;
		background: var(--ui-bg);
		color: var(--ui-text-muted);
	}

	.tile__preview img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		transition: transform 0.3s ease;
	}

	.tile__preview .tile__preview-icon {
		width: 72px;
		height: 72px;
		border-radius: 14px;
		object-fit: cover;
	}

	.tile__body {
		display: flex;
		flex: 1;
		flex-direction: column;
		padding: 10px 12px 12px;
	}

	.tile__head {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.tile__icon {
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		border-radius: 8px;
		object-fit: cover;
	}

	.tile__titles {
		flex: 1;
		flex-direction: column;
		align-items: stretch;
		gap: 1px;
	}

	.tile .title {
		display: -webkit-box;
		font-size: 14px;
		line-height: 1.25;
		white-space: normal;
		overflow-wrap: anywhere;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
	}

	.tile .author {
		overflow: hidden;
		flex-shrink: 1;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.tile__foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-top: auto;
	}

	@keyframes card-in {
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
