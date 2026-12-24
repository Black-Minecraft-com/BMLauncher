<script lang="ts">
	import PixelBar from '#lib/ui/PixelBar.svelte';
	import { partOf } from '#lib/ui/pixelBar.ts';
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { backendText } from '#lib/i18n/backend.ts';
	import Modal from './Modal.svelte';
	import PixelSays from './PixelSays.svelte';
	import { launcherUpdate as lu } from './launcherUpdate.svelte.ts';

	const kind = $derived(lu.popup);
	const info = $derived(lu.state?.update ?? null);
	const items = $derived(lu.changes(info));
	const downloading = $derived(!!lu.state?.downloading);
	const failed = $derived(lu.actionError ?? (downloading ? null : (lu.state?.error ?? null)));
	const ready = $derived(!!info?.downloaded);

	onMount(() => {
		void lu.init();
	});

	$effect(() => {
		if (kind === 'required' && info && !info.downloaded && !downloading && !failed) void lu.download();
	});
</script>

{#if kind && info}
	<Modal
		title={kind === 'required' ? t('lupdate.requiredTitle') : t('lupdate.optionalTitle')}
		onclose={() => undefined}
		locked
		wide
	>
		<PixelSays>
			{kind === 'required'
				? t('lupdate.requiredText', { version: info.version })
				: t('lupdate.optionalText', { version: info.version, current: lu.state?.current ?? '' })}
		</PixelSays>
		{#if items.length}
			<section class="changes">
				<h3 class="changes__title">{t('lupdate.changes')}</h3>
				<ul class="changes__list">
					{#each items as item, i (i)}<li>{item}</li>{/each}
				</ul>
			</section>
		{/if}
		{#if downloading}
			<div class="bar">
				<PixelBar part={partOf(lu.percent)} label={t('lupdate.downloading')} />
				<span class="status">
					{lu.percent === null ? t('lupdate.downloading') : t('lupdate.downloadingPercent', { percent: lu.percent })}
				</span>
			</div>
		{:else if lu.installing}
			<p class="status">{t('lupdate.installing')}</p>
		{:else if failed}
			<p class="status status--error">{t('lupdate.failed')}</p>
			<p class="status status--detail">{backendText(failed)}</p>
		{:else if kind === 'required' && ready}
			<p class="status">{t('lupdate.ready')}</p>
		{/if}
		{#snippet actions()}
			{#if kind === 'required'}
				{#if failed && !lu.installing}
					<button type="button" class="ui-btn" onclick={() => lu.skipForNow()}>{t('lupdate.playAnyway')}</button>
					<button type="button" class="ui-btn ui-btn--accent" onclick={() => (ready ? lu.install() : lu.download())}>
						{t('lupdate.retry')}
					</button>
				{:else}
					<button type="button" class="ui-btn ui-btn--accent" disabled={!ready || lu.installing} onclick={() => lu.install()}>
						{t('lupdate.install')}
					</button>
				{/if}
			{:else}
				<button type="button" class="ui-btn" disabled={lu.installing || downloading} onclick={() => lu.postpone()}>
					{t('lupdate.later')}
				</button>
				<button type="button" class="ui-btn ui-btn--accent" disabled={lu.installing || downloading} onclick={() => lu.install()}>
					{failed ? t('lupdate.retry') : t('lupdate.install')}
				</button>
			{/if}
		{/snippet}
	</Modal>
{/if}

<style>
	.changes__title {
		margin: 0 0 6px;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
	}

	.changes__list {
		display: flex;
		flex-direction: column;
		gap: 4px;
		max-height: min(36vh, 320px);
		margin: 0;
		padding-left: 1.2em;
		overflow-y: auto;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	.bar {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.status {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.status--error {
		color: var(--ui-danger);
	}

	.status--detail {
		margin-top: -6px;
	}
</style>
