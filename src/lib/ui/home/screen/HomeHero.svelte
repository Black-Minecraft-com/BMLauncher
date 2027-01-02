<script lang="ts">
	import { Boxes } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { appHref } from '#lib/navigateApp.ts';
	import { createDialog } from '../../create/createDialog.svelte.ts';
	import { downloads } from '../../downloads/downloads.svelte.ts';
	import LockSticker from '../../instance/LockSticker.svelte';
	import { iconFor, iconForVersion } from '../../library/spareIcon.svelte.ts';
	import { tiltOf } from '../../tilt.ts';
	import { tip } from '../../tooltip.ts';
	import { describeVersion, displayName, formatLastPlayed, formatPlayTime, splitVersionId } from '../describe.ts';
	import TroubleMark from '../../trouble/TroubleMark.svelte';
	import HeroActions from './HeroActions.svelte';
	import HeroTools from './HeroTools.svelte';
	import type { HomeScreenState } from './homeScreen.svelte.ts';

	let { home }: { home: HomeScreenState } = $props();

	const ready = $derived(home.prefs.ready);
	const heroRow = $derived(home.hero.row);
	const title = $derived.by(() => {
		if (!heroRow) return '';
		const name = displayName(heroRow);
		const suffix = ` (${splitVersionId(heroRow.sourceVersionId).game})`;
		return name.endsWith(suffix) ? name.slice(0, -suffix.length) || name : name;
	});
	const pendingVersion = $derived(home.hero.pendingVersion);
	const look = $derived(heroRow ? null : downloads.lookOf(pendingVersion));
	const icon = $derived(heroRow ? iconFor(heroRow) : (look?.icon ?? iconForVersion(pendingVersion)));
</script>

<section class="hero" aria-busy={!ready}>
	<LockSticker locked={!!heroRow?.locked} size={24}>
		<div
			class="hero__icon"
			class:hero__icon--play={!!heroRow}
			aria-hidden="true"
			style:--tilt={tiltOf(heroRow?.rowId ?? pendingVersion ?? '', 3)}
			ondblclick={() => home.playByDoubleClick()}
			use:tip={{ text: heroRow ? t('home.dblclickPlay') : '', side: 'bottom' }}
		>
			{#if icon}
				<img src={icon} alt="" width="72" height="72" />
			{:else}
				<Boxes size={30} strokeWidth={1.7} />
			{/if}
		</div>
	</LockSticker>
	<div class="hero__info" role="presentation" ondblclick={() => home.playByDoubleClick()}>
		{#if !ready}
			<div class="hero__title hero__title--ghost"></div>
			<div class="hero__meta hero__meta--ghost"></div>
		{:else if heroRow}
			<div class="hero__title">
				<a
					class="hero__link"
					href={appHref(`/instances/browse?row=${encodeURIComponent(heroRow.rowId)}&label=${encodeURIComponent(displayName(heroRow))}`)}
					use:tip={{ text: `${t('home.openInstance')} · ${displayName(heroRow)}`, side: 'top' }}
					ondblclick={(e) => e.stopPropagation()}
				>
					{title}
				</a>
			</div>
			<div class="hero__meta">{describeVersion(heroRow.sourceVersionId)}</div>
			<div class="hero__played">
				{formatLastPlayed(heroRow.lastPlayed)}{heroRow.totalSeconds > 60 ? ` · ${t('common.totalTime', { time: formatPlayTime(heroRow.totalSeconds) })}` : ''}
			</div>
		{:else if pendingVersion}
			<div class="hero__title">{look?.name ?? displayName({ kind: 'primary', label: '', sourceVersionId: pendingVersion })}</div>
			<div class="hero__meta">{describeVersion(pendingVersion)}</div>
			<div class="hero__played">{home.hero.installingId ? t('common.installing') : t('home.notDownloaded')}</div>
		{:else if home.firstGame && home.nick}
			<div class="hero__title">Minecraft {home.firstGame}</div>
			<div class="hero__meta">{t('home.first.text')}</div>
			<button type="button" class="hero__other" onclick={() => createDialog.show()}>{t('home.first.other')}</button>
		{:else}
			<div class="hero__title">{t('home.emptyTitle')}</div>
			<div class="hero__meta">{t('home.emptyText')}</div>
		{/if}
	</div>
	<TroubleMark rowId={heroRow?.rowId} />
	<HeroTools {home} />
	<HeroActions {home} />
</section>

<style>
	.hero__other {
		align-self: flex-start;
		margin-top: 4px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		text-align: left;
		text-decoration: underline;
		text-underline-offset: 3px;
		cursor: pointer;
	}

	.hero__other:hover {
		color: var(--ui-text-strong);
	}

	.hero {
		display: flex;
		align-items: center;
		gap: 18px;
		padding: 20px;
		border-radius: 20px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.hero__icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 80px;
		height: 80px;
		flex-shrink: 0;
		overflow: hidden;
		border: 2.5px solid var(--ui-ink);
		border-radius: 18px;
		background: var(--ui-pixel-card);
		box-shadow: 4px 4px 0 var(--ui-ink);
		color: var(--ui-accent);
		transform: rotate(var(--tilt, -3deg));
	}

	.hero__icon--play {
		cursor: pointer;
	}

	.hero__icon img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.hero__info {
		container-type: inline-size;
		flex: 1;
		min-width: 0;
		-webkit-user-select: none;
		user-select: none;
	}

	.hero__title {
		overflow: hidden;
		color: var(--ui-text-strong);
		font-family: var(--ui-head);
		font-size: 24px;
		font-weight: 800;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.hero__title:has(.hero__link) {
		overflow: visible;
		margin-inline: -6px;
	}

	.hero__meta {
		margin-top: 3px;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.hero__played {
		margin-top: 2px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.hero__link {
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
		overflow-wrap: anywhere;
		white-space: normal;
		font-size: clamp(17px, 7.5cqi, 24px);
		line-height: 1.25;
		border-radius: 8px;
		padding: 4px 6px;
		color: inherit;
		text-decoration: none;
		transition: color 0.15s ease;
	}

	.hero__link:hover {
		color: var(--ui-accent);
		background: var(--ui-accent-tint);
	}

	.hero__title--ghost,
	.hero__meta--ghost {
		width: 55%;
		height: 18px;
		border-radius: 6px;
		background: var(--ui-surface-hover);
	}

	.hero__meta--ghost {
		width: 35%;
		height: 12px;
	}
</style>
