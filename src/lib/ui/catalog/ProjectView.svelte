<script lang="ts">
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import ProxyNotice from '#lib/ui/ProxyNotice.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { onMount, untrack, type Snippet } from 'svelte';
	import { ArrowLeft } from '@lucide/svelte';
	import VersionsTab from './VersionsTab.svelte';
	import ChangelogTab from './ChangelogTab.svelte';
	import { projectAccent } from './accent';
	import type { CardState, FilterPick, Hit, InstallTarget } from './types';
	import { openBodyLink } from './project/bodyLinks';
	import ProjectBody from './project/ProjectBody.svelte';
	import ProjectGallery from './project/ProjectGallery.svelte';
	import ProjectHead from './project/ProjectHead.svelte';
	import ProjectLightbox from './project/ProjectLightbox.svelte';
	import ProjectSide from './project/ProjectSide.svelte';
	import ProjectTabs from './project/ProjectTabs.svelte';
	import { ProjectPage } from './project/projectPage.svelte.ts';

	let {
		projectId,
		hit = null,
		state: cardState,
		disabled = false,
		installLabel,
		installedVersion = null,
		target = null,
		oninstall,
		oninstallversion,
		onremove,
		onopen,
		onback,
		onfilter,
		onplay,
		playing = false,
		targetName = null,
		askWhere = false,
		onchangetarget,
		fixed = false,
		notice
	}: {
		projectId: string;
		hit?: Hit | null;
		state: CardState;
		disabled?: boolean;
		installLabel?: string;
		installedVersion?: string | null;
		target?: InstallTarget | null;
		oninstall: () => void;
		oninstallversion?: (versionId: string) => void;
		onremove?: () => void;
		onopen?: () => void;
		onback: () => void;
		onfilter?: (kind: FilterPick, id: string) => void;
		onplay?: () => void;
		playing?: boolean;
		targetName?: string | null;
		askWhere?: boolean;
		onchangetarget?: () => void;
		fixed?: boolean;
		notice?: Snippet;
	} = $props();

	const page = untrack(() => new ProjectPage(() => projectId));
	let lightbox = $state<number | null>(null);

	const details = $derived(page.details);
	const tab = $derived(page.tab);
	const accent = $derived(projectAccent(details?.color ?? hit?.color ?? null));
	const pickable = $derived(!!oninstallversion && !!target && !disabled);

	$effect(() => {
		if (installedVersion) void page.loadVersions();
	});

	onMount(() => void page.open());
</script>

<div class="page">
	<button type="button" class="back" onclick={onback}><ArrowLeft size={15} /> {t('project.back')}</button>

	<ProjectHead
		{page}
		{projectId}
		{hit}
		state={cardState}
		{disabled}
		{installLabel}
		{installedVersion}
		{oninstall}
		{onremove}
		{onopen}
		{onfilter}
		{onplay}
		{playing}
		{targetName}
		{askWhere}
		{onchangetarget}
	/>

	{@render notice?.()}

	<ProxyNotice />

	{#if page.error}<div class="ui-error" role="alert">{page.error}<ProxyFix text={page.error} onretry={() => void page.open()} /></div>{/if}

	<ProjectTabs {page} {accent} />

	<div class="cols">
		<div class="main">
			{#if tab === 'description'}
				{#if !details && !page.error}
					<div class="ghost"></div>
				{:else if details?.bodyHtml.trim()}
					<ProjectBody html={details.bodyHtml} />
				{:else if details}
					<p class="empty">{t('project.noBody')}</p>
				{/if}
			{:else if tab === 'gallery' && details}
				<ProjectGallery gallery={details.gallery} onpick={(i) => (lightbox = i)} />
			{:else if tab === 'versions' || tab === 'changelog'}
				{#if page.versionsError}
					<div class="ui-error">{page.versionsError}<ProxyFix text={page.versionsError} onretry={() => void page.loadVersions()} /></div>
				{:else if !page.versions}
					<div class="versions ui-glass" aria-busy="true">
						{#each [0, 1, 2, 3, 4] as i (i)}
							<span class="ver--ghost" style:animation-delay={`${i * 60}ms`}></span>
						{/each}
					</div>
				{:else if page.versions.length === 0}
					<p class="empty">{t('project.noVersions')}</p>
				{:else if tab === 'versions'}
					<VersionsTab versions={page.versions} {installedVersion} {target} {pickable} {fixed} busy={cardState === 'busy'} {oninstallversion} {accent} />
				{:else}
					<ChangelogTab versions={page.versions} color={accent?.bg ?? null} onlink={openBodyLink} />
				{/if}
			{/if}
		</div>

		<ProjectSide {page} {onfilter} />
	</div>
</div>

<ProjectLightbox gallery={details?.gallery ?? []} bind:index={lightbox} />

<style>
	.page {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
		padding-bottom: 24px;
		animation: view-in 0.2s ease both;
	}

	@keyframes view-in {
		from {
			opacity: 0;
			transform: translateY(4px);
		}
	}

	.back {
		display: inline-flex;
		align-self: flex-start;
		align-items: center;
		gap: 6px;
		padding: 5px 10px 5px 6px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	.back:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.cols {
		display: flex;
		align-items: flex-start;
		gap: 14px;
	}

	.main {
		flex: 1;
		min-width: 0;
	}

	.ghost {
		height: 320px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		animation: pulse 1.2s ease-in-out infinite alternate;
	}

	@keyframes pulse {
		to {
			opacity: 0.55;
		}
	}

	.empty {
		margin: 0;
		padding: 20px;
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.versions {
		display: flex;
		flex-direction: column;
		gap: 2px;
		margin: 0;
		padding: 6px;
		border-radius: var(--ui-radius-lg);
		list-style: none;
	}

	.ver--ghost {
		height: 46px;
		border-radius: 8px;
		animation: ver-pulse 1.4s ease-in-out infinite both;
	}

	.ver--ghost:nth-child(odd) {
		background: var(--ui-surface-hover);
	}

	@keyframes ver-pulse {
		50% {
			opacity: 0.5;
		}
	}
</style>
