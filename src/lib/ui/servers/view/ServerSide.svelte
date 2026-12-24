<script lang="ts">
	import { BookOpen, Check, Copy, ExternalLink, Globe, Layers, MessageCircle, ShoppingBag } from '@lucide/svelte';
	import { has, intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { categoryName } from '../../catalog/labels';
	import { openExternal } from '../../externalLink.svelte.ts';
	import { tip } from '../../tooltip';
	import { serverCategoryIcon } from '../serverMeta';
	import { languageName } from '../types';
	import type { ServerFilterKind } from './filterKind';
	import type { ServerPage } from './serverPage.svelte.ts';

	let { page, onfilter }: { page: ServerPage; onfilter: (kind: ServerFilterKind, value: string) => void } = $props();

	const LINK_ICONS = { site: Globe, discord: MessageCircle, wiki: BookOpen, store: ShoppingBag } as const;
	const VERSIONS_SHOWN = 10;

	let allVersions = $state(false);

	const details = $derived(page.details);
	const server = $derived(page.server);
	const versions = $derived(page.versions);
	const intl = $derived(intlTag());
	const shownVersions = $derived(allVersions ? versions : versions.slice(0, VERSIONS_SHOWN));
</script>

<aside class="side">
	<section class="card ui-glass">
		<h3 class="card__title">{t('servers.address')}</h3>
		<button type="button" class="address" onclick={() => page.copyAddress()}>
			<span class="address__text">{server.address}</span>
			{#if page.copied}<Check size={14} class="address__ico address__ico--ok" />{:else}<Copy size={14} class="address__ico" />{/if}
		</button>
	</section>

	<section class="card ui-glass">
		{#if server.contentKind === 'modpack' && server.packName}
			<div class="pack">
				{#if server.packIcon}<img src={server.packIcon} alt="" width="36" height="36" />{:else}<span class="pack__empty"><Layers size={16} /></span>{/if}
				<span class="pack__text">
					<span class="pack__name">{server.packName}</span>
					<span class="pack__hint">{t('servers.packHint')}</span>
				</span>
			</div>
		{:else}
			<span class="card__label card__label--hint" use:tip={{ text: t('servers.versionsTip'), side: 'top' }}>{t('servers.versions')}</span>
			<div class="pills">
				{#each shownVersions as v (v)}
					<button
						type="button"
						class="pill pill--pick"
						use:tip={{ text: t('servers.filterBy.version', { value: v }), side: 'top' }}
						onclick={() => onfilter('versions', v)}>{v}</button
					>
				{/each}
				{#if versions.length > VERSIONS_SHOWN}
					<button type="button" class="pill pill--more" onclick={() => (allVersions = !allVersions)}>
						{allVersions ? t('common.collapse') : t('common.more', { n: versions.length - VERSIONS_SHOWN })}
					</button>
				{/if}
			</div>
		{/if}
			{#if server.region}
				<span class="card__label">{t('filter.region')}</span>
				{@const region = has(`server.region.${server.region}`) ? t(`server.region.${server.region}`) : server.region}
				<div class="pills">
					<button
						type="button"
						class="pill pill--pick"
						use:tip={{ text: t('servers.filterBy.region', { value: region }), side: 'top' }}
						onclick={() => onfilter('regions', server.region!)}
					>
						<Globe size={12} />
						{region}
					</button>
				</div>
			{/if}
			{#if server.languages.length}
				<span class="card__label">{t('filter.language')}</span>
				<div class="pills">
					{#each [...new Set(server.languages)] as l (l)}
						{@const name = languageName(l, intl)}
						<button
							type="button"
							class="pill pill--pick"
							use:tip={{ text: t('servers.filterBy.language', { value: name }), side: 'top' }}
							onclick={() => onfilter('languages', l)}>{name}</button
						>
					{/each}
				</div>
			{/if}
			{#if server.categories.length}
				<span class="card__label">{t('servers.genres')}</span>
				<div class="pills">
					{#each [...new Set(server.categories)] as c (c)}
						<button
							type="button"
							class="pill pill--pick"
							use:tip={{ text: t('servers.filterBy.genre', { value: categoryName(c) }), side: 'top' }}
							onclick={() => onfilter('categories', c)}
						>
							{#if serverCategoryIcon(c)}<span class="pill__icon">{@html serverCategoryIcon(c)}</span>{/if}
							{categoryName(c)}
						</button>
					{/each}
				</div>
			{/if}
	</section>

	{#if details?.links.length}
		<section class="card ui-glass">
			<h3 class="card__title">{t('project.links')}</h3>
			{#each details.links as l, i (i)}
				{@const Icon = LINK_ICONS[l.kind as keyof typeof LINK_ICONS] ?? ExternalLink}
				<button type="button" class="link" onclick={() => openExternal(l.url)}>
					<Icon size={15} />
					<span>{has(`servers.link.${l.kind}`) ? t(`servers.link.${l.kind}`) : l.kind}</span>
					<ExternalLink size={12} class="link__ext" />
				</button>
			{/each}
		</section>
	{/if}
</aside>

<style>
	.side {
		display: flex;
		flex-direction: column;
		gap: 10px;
		width: 260px;
		flex-shrink: 0;
	}

	.card {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 12px 14px;
		border-radius: var(--ui-radius);
	}

	.card__title {
		margin: 0 0 2px;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
	}

	.card__label {
		margin-top: 4px;
		color: var(--ui-text-muted);
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
	}

	.card__label--hint {
		align-self: flex-start;
		cursor: help;
	}

	.address {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 8px 10px;
		border: 0;
		border-radius: 8px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text);
		font: inherit;
		font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
		font-size: 12px;
		cursor: pointer;
	}

	.address__text {
		flex: 1;
		overflow: hidden;
		text-align: left;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.address :global(.address__ico) {
		flex-shrink: 0;
		color: var(--ui-text-muted);
	}

	.address :global(.address__ico--ok) {
		color: var(--ui-accent);
	}

	.pack {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.pack img,
	.pack__empty {
		flex-shrink: 0;
		width: 36px;
		height: 36px;
		border-radius: 8px;
		object-fit: cover;
	}

	.pack__empty {
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--ui-field);
		color: var(--ui-text-muted);
	}

	.pack__text {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}

	.pack__name {
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
	}

	.pack__hint {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.pills {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	.pill {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding: 2px 8px;
		border: 0;
		border-radius: 999px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 12px;
		font-variant-numeric: tabular-nums;
	}

	.pill--pick {
		cursor: pointer;
	}

	.pill--pick:hover:not(:disabled):not(.pill--on) {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.pill--more {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
		cursor: pointer;
	}

	.pill__icon {
		display: inline-flex;
		width: 12px;
		height: 12px;
	}

	.pill__icon :global(svg) {
		width: 100%;
		height: 100%;
	}

	.link {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		padding: 6px 8px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
	}

	.link span {
		flex: 1;
	}

	.link:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.link :global(.link__ext) {
		color: var(--ui-text-muted);
	}
</style>
