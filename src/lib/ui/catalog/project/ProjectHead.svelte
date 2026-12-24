<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { Clock, Download, Heart, Package } from '@lucide/svelte';
	import CategoryChip from '../CategoryChip.svelte';
	import { isCurseForgeId } from '../catalogSource.svelte.ts';
	import InstallAction from '../InstallAction.svelte';
	import { formatCount, relativeTime, type CardState, type FilterPick, type Hit } from '../types';
	import type { ProjectPage } from './projectPage.svelte.ts';

	let {
		page,
		projectId,
		hit,
		state: cardState,
		disabled,
		installLabel,
		installedVersion,
		oninstall,
		onremove,
		onopen,
		onfilter,
		onplay,
		playing,
		targetName,
		askWhere,
		onchangetarget
	}: {
		page: ProjectPage;
		projectId: string;
		hit: Hit | null;
		state: CardState;
		disabled: boolean;
		installLabel?: string;
		installedVersion: string | null;
		oninstall: () => void;
		onremove?: () => void;
		onopen?: () => void;
		onfilter?: (kind: FilterPick, id: string) => void;
		onplay?: () => void;
		playing: boolean;
		targetName: string | null;
		askWhere: boolean;
		onchangetarget?: () => void;
	} = $props();

	const details = $derived(page.details);
	const title = $derived(details?.title ?? hit?.title ?? '');
	const description = $derived(details?.description ?? hit?.description ?? '');
	const icon = $derived(details?.iconUrl ?? hit?.iconUrl ?? null);
	const author = $derived(details?.members[0]?.name ?? hit?.author ?? '');
	const chips = $derived(details?.categories ?? hit?.categories ?? []);
	const installedName = $derived(page.versionName(installedVersion));
</script>

<header class="head ui-glass">
	{#if icon}
		<img class="head__icon ui-pic" src={icon} alt="" width="84" height="84" />
	{:else}
		<span class="head__icon head__icon--empty ui-pic"><Package size={34} /></span>
	{/if}
	<div class="head__main">
		<h1 class="head__title">{title}</h1>
		{#if author}<span class="head__author">{t('card.by', { author })}</span>{/if}
		<p class="head__desc">{description}</p>
		<div class="head__meta">
			{#if details || hit}
				<span class="stat"><Download size={13} /> <strong>{formatCount(details?.downloads ?? hit?.downloads ?? 0)}</strong></span>
				{#if !isCurseForgeId(projectId)}<span class="stat"><Heart size={13} /> <strong>{formatCount(details?.follows ?? hit?.follows ?? 0)}</strong></span>{/if}
			{/if}
			{#if details?.updated || hit?.updated}
				<span class="stat stat--muted"><Clock size={12} /> {relativeTime(details?.updated ?? hit?.updated ?? '')}</span>
			{/if}
			{#each [...new Set(chips)].slice(0, 6) as c (c)}<CategoryChip id={c} onpick={onfilter ? () => onfilter('category', c) : undefined} />{/each}
		</div>
	</div>
	<div class="head__action">
		<InstallAction state={cardState} {title} color={details?.color ?? hit?.color ?? null} {disabled} {installLabel} {oninstall} {onremove} {onopen} {onplay} {playing} />
		{#if installedName && (cardState === 'installed' || cardState === 'other')}
			<span class="head__where">
				<span class="head__installed">
					{targetName ? t('project.installedIn', { name: targetName, version: installedName }) : t('project.installedVersion', { name: installedName })}
				</span>
				{#if onchangetarget}<button type="button" class="head__change" onclick={onchangetarget}>{t('project.change')}</button>{/if}
			</span>
		{:else if cardState !== 'installed' && onchangetarget}
			{#if !askWhere && targetName}
				<span class="head__where">
					<span class="head__installed">{t('project.willInstall', { name: targetName })}</span>
					<button type="button" class="head__change" onclick={onchangetarget}>{t('project.change')}</button>
				</span>
			{/if}
		{:else if targetName && cardState !== 'installed'}
			<span class="head__installed">{t('project.willInstall', { name: targetName })}</span>
		{/if}
	</div>
</header>

<style>
	.head {
		display: flex;
		align-items: flex-start;
		gap: 16px;
		padding: 16px;
		border-radius: var(--ui-radius-lg);
	}

	.head__icon {
		flex-shrink: 0;
		width: 84px;
		height: 84px;
		border-radius: 16px;
		object-fit: cover;
	}

	.head__icon--empty {
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--ui-field);
		color: var(--ui-text-muted);
	}

	.head__main {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.head__title {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 22px;
		font-weight: 700;
		line-height: 1.2;
	}

	.head__author {
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.head__desc {
		margin: 4px 0 0;
		color: var(--ui-text-soft);
		font-size: 14px;
		line-height: 1.45;
	}

	.head__meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px 12px;
		margin-top: 8px;
	}

	.head__action {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		align-items: flex-end;
		gap: 6px;
	}

	.head__where {
		display: inline-flex;
		align-items: baseline;
		gap: 6px;
		max-width: 100%;
	}

	.head__change {
		padding: 0;
		border: 0;
		background: none;
		color: var(--ui-accent);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.head__change:hover {
		text-decoration: underline;
	}

	.head__installed {
		max-width: 280px;
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.stat {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.stat strong {
		color: var(--ui-text-strong);
		font-weight: 600;
	}

	.stat--muted {
		color: var(--ui-text-muted);
	}
</style>
