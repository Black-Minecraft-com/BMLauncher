<script lang="ts">
	import { ArrowLeft, Boxes, RotateCw } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { appHref, navigateApp } from '#lib/navigateApp.ts';
	import { arrivals } from '#lib/ui/arriving/arrivals.svelte.ts';
	import { downloads } from '#lib/ui/downloads/downloads.svelte.ts';
	import JobRow from '#lib/ui/downloads/JobRow.svelte';
	import { displayName } from '#lib/ui/home/describe.ts';
	import { library } from '#lib/ui/library.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { tip } from '#lib/ui/tooltip.ts';

	const name = $derived(page.url.searchParams.get('pack') ?? '');
	const arrival = $derived(arrivals.named(name));
	const job = $derived(downloads.live((j) => j.kind === 'modpack' && j.title === name));
	const retried = $derived(
		arrival?.state === 'stopped' ? downloads.finished.find((j) => j.kind === 'modpack' && j.title === name && j.state === 'done' && j.startedAt >= arrival.since) : null
	);
	const readyId = $derived(arrival?.rowId ?? retried?.rowId ?? null);
	const going = $derived(!!job || arrival?.state === 'going');
	let asked = '';

	$effect(() => {
		if (!readyId) return;
		const row = library.rows.find((r) => r.rowId === readyId);
		if (row) {
			void goto(appHref(`/instances/browse?${new URLSearchParams({ row: row.rowId, label: displayName(row) })}`), { replaceState: true });
			return;
		}
		if (asked === readyId) return;
		asked = readyId;
		void library.refresh();
	});

	function leave() {
		void navigateApp('/instances');
	}
</script>

<svelte:head><title>{name}</title></svelte:head>

<div class="page">
	<header class="head">
		<button type="button" class="ui-icon-btn" data-pad-back aria-label={t('browse.backTip')} use:tip={{ text: t('browse.backTip'), side: 'bottom' }} onclick={leave}>
			<ArrowLeft size={17} />
		</button>
		{#if arrival?.icon}
			<img class="icon" src={arrival.icon} alt="" width="48" height="48" />
		{:else}
			<span class="icon icon--empty"><Boxes size={22} strokeWidth={1.7} /></span>
		{/if}
		<div class="text">
			<h1>{name}</h1>
			{#if arrival?.about}<span class="about">{arrival.about}</span>{/if}
		</div>
		{#if arrival && !going && !readyId}
			<button type="button" class="ui-btn ui-btn--accent" onclick={arrival.again}><RotateCw size={15} /> {t('common.retry')}</button>
		{/if}
	</header>
	<PixelSays>{t(going || readyId ? 'arriving.going' : arrival ? 'arriving.stopped' : 'arriving.gone')}</PixelSays>
	{#if job}
		<ul class="job"><JobRow {job} /></ul>
	{:else if !going && !arrival}
		<button type="button" class="ui-btn list" onclick={leave}>{t('browse.toList')}</button>
	{/if}
</div>

<style>
	.page {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 16px;
		min-height: 0;
	}

	.head {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 12px;
	}

	.icon {
		flex-shrink: 0;
		width: 48px;
		height: 48px;
		border-radius: 12px;
		object-fit: cover;
	}

	.icon--empty {
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--ui-surface);
		color: var(--ui-text-muted);
	}

	.text {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	h1 {
		margin: 0;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 20px;
		font-weight: 700;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.about {
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.job {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.list {
		align-self: flex-start;
	}
</style>
