<script lang="ts">
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { BookOpen, Bug, Code, ExternalLink, Globe, HandHeart, MessageCircle, Scale } from '@lucide/svelte';
	import { tip } from '../../tooltip';
	import { categoryName } from '../labels';
	import type { FilterPick } from '../types';
	import { familiesOf, releasesOf } from './gameVersions';
	import type { ProjectPage } from './projectPage.svelte.ts';

	let { page, onfilter }: { page: ProjectPage; onfilter?: (kind: FilterPick, id: string) => void } = $props();

	const LINK_ICONS = { source: Code, issues: Bug, wiki: BookOpen, discord: MessageCircle, donate: HandHeart } as const;
	const SITE_PATHS: Record<string, string> = {
		mod: 'mod',
		modpack: 'modpack',
		resourcepack: 'resourcepack',
		shader: 'shader',
		datapack: 'datapack',
		plugin: 'plugin'
	};
	const VERSIONS_SHOWN = 11;
	const dateFormat = new Intl.DateTimeFormat(intlTag(), { day: 'numeric', month: 'long', year: 'numeric' });

	let allGameVersions = $state(false);

	const details = $derived(page.details);
	const releases = $derived(releasesOf(details?.gameVersions ?? []));
	const families = $derived(familiesOf(details?.gameVersions ?? [], releases));
	const shownFamilies = $derived(allGameVersions ? families : families.slice(0, VERSIONS_SHOWN));
	const siteUrl = $derived(
		details ? (details.pageUrl ?? `https://modrinth.black/${SITE_PATHS[details.projectType] ?? 'project'}/${details.slug || details.projectId}`) : null
	);
	const siteName = $derived(details?.pageUrl ? 'curseforge.com' : 'modrinth.black');

	function formatDate(iso: string): string {
		const at = Date.parse(iso);
		return Number.isNaN(at) ? '' : dateFormat.format(at);
	}

	function sideLabel(side: string): string {
		if (side === 'required') return t('project.side.required');
		if (side === 'optional') return t('project.side.optional');
		if (side === 'unsupported') return t('project.side.unsupported');
		return t('project.side.unknown');
	}
</script>

{#snippet pill(kind: FilterPick, id: string, label: string)}
	{#if onfilter}
		<button type="button" class="pill pill--pick" onclick={() => onfilter(kind, id)}>{label}</button>
	{:else}
		<span class="pill">{label}</span>
	{/if}
{/snippet}

<aside class="side">
	{#if details}
		<section class="card ui-glass">
			<h3 class="card__title">{t('project.compat')}</h3>
			{#if releases.length}
				<span class="card__label">Minecraft</span>
				<div class="pills">
					{#each shownFamilies as f (f.label)}
						{#if onfilter}
							<button
								type="button"
								class="pill pill--pick"
								use:tip={{ text: f.all.length > 1 ? f.all.join(', ') : '', side: 'top' }}
								onclick={() => onfilter('version', f.pick)}
							>
								{f.label}
							</button>
						{:else}
							<span class="pill" use:tip={{ text: f.all.length > 1 ? f.all.join(', ') : '', side: 'top' }}>{f.label}</span>
						{/if}
					{/each}
					{#if families.length > VERSIONS_SHOWN}
						<button type="button" class="pill pill--pick" onclick={() => (allGameVersions = !allGameVersions)}>
							{allGameVersions ? t('common.collapse') : `+${families.length - VERSIONS_SHOWN}`}
						</button>
					{/if}
				</div>
			{/if}
			{#if details.loaders.length}
				<span class="card__label">{t('filter.loader')}</span>
				<div class="pills">
					{#each [...new Set(details.loaders)] as l (l)}{@render pill('loader', l, categoryName(l))}{/each}
				</div>
			{/if}
			{#if (details.projectType === 'mod' || details.projectType === 'modpack') && details.clientSide}
				<span class="card__label">{t('filter.environment')}</span>
				<div class="sides">
					<span>{t('filter.env.client')}: <strong>{sideLabel(details.clientSide)}</strong></span>
					<span>{t('filter.env.server')}: <strong>{sideLabel(details.serverSide)}</strong></span>
				</div>
			{/if}
		</section>

		<section class="card ui-glass">
			<h3 class="card__title">{t('project.links')}</h3>
			<div class="links">
				{#if siteUrl}
					<button type="button" class="link" onclick={() => openExternal(siteUrl)}>
						<Globe size={15} /> <span>{siteName}</span> <ExternalLink size={12} class="link__ext" />
					</button>
				{/if}
				{#each details.links as l (l.url)}
					{@const Icon = LINK_ICONS[l.kind as keyof typeof LINK_ICONS] ?? ExternalLink}
					<button type="button" class="link" onclick={() => openExternal(l.url)}>
						<Icon size={15} /> <span>{t(`project.link.${l.kind}`)}</span> <ExternalLink size={12} class="link__ext" />
					</button>
				{/each}
			</div>
		</section>

		{#if details.members.length}
			<section class="card ui-glass">
				<h3 class="card__title">{t('project.authors')}</h3>
				<ul class="members">
					{#each details.members as m (m.name)}
						<li class="member">
							{#if m.avatarUrl}<img src={m.avatarUrl} alt="" width="28" height="28" loading="lazy" />{:else}<span class="member__empty"></span>{/if}
							<span class="member__text">
								<span class="member__name">{m.name}</span>
								{#if m.role}<span class="member__role">{m.role}</span>{/if}
							</span>
						</li>
					{/each}
				</ul>
			</section>
		{/if}

		<section class="card ui-glass">
			<h3 class="card__title">{t('project.details')}</h3>
			<div class="facts">
				{#if details.licenseId || details.licenseName}
					<span class="fact">
						<Scale size={14} />
						{#if details.licenseUrl}
							<button type="button" class="fact__link" onclick={() => openExternal(details!.licenseUrl!)}>{details.licenseName || details.licenseId}</button>
						{:else}
							{details.licenseName || details.licenseId}
						{/if}
					</span>
				{/if}
				{#if details.published}<span class="fact">{t('project.published', { date: formatDate(details.published) })}</span>{/if}
				{#if details.updated}<span class="fact">{t('project.updated', { date: formatDate(details.updated) })}</span>{/if}
			</div>
		</section>
	{:else if !page.error}
		<div class="ghost ghost--side"></div>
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

	.ghost {
		height: 320px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		animation: pulse 1.2s ease-in-out infinite alternate;
	}

	.ghost--side {
		height: 220px;
	}

	@keyframes pulse {
		to {
			opacity: 0.55;
		}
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

	.pills {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.pill {
		display: inline-flex;
		align-items: center;
		padding: 6px 10px;
		border: 0;
		border-radius: 999px;
		background-color: var(--ui-chip);
		background-image: linear-gradient(180deg, rgb(255 255 255 / 0.05), rgb(255 255 255 / 0) 55%);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		font-variant-numeric: tabular-nums;
		line-height: 1;
		white-space: nowrap;
	}

	.pill--pick {
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease,
			transform 0.15s ease;
	}

	.pill--pick:hover {
		background-color: color-mix(in srgb, var(--ui-chip) 90%, #fff);
		color: var(--ui-text-strong);
	}

	.pill--pick:active {
		transform: scale(0.95);
	}

	.sides {
		display: flex;
		flex-direction: column;
		gap: 2px;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.sides strong {
		color: var(--ui-text-strong);
		font-weight: 600;
	}

	.links {
		display: flex;
		flex-direction: column;
		gap: 2px;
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

	.members {
		display: flex;
		flex-direction: column;
		gap: 6px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.member {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.member img,
	.member__empty {
		flex-shrink: 0;
		width: 28px;
		height: 28px;
		border-radius: 50%;
		background: var(--ui-field);
	}

	.member__text {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}

	.member__name {
		color: var(--ui-text-strong);
		font-size: 13px;
	}

	.member__role {
		color: var(--ui-text-muted);
		font-size: 11px;
	}

	.facts {
		display: flex;
		flex-direction: column;
		gap: 4px;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.fact {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}

	.fact__link {
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--ui-accent);
		font: inherit;
		cursor: pointer;
	}
</style>
