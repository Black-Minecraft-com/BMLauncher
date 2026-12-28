<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import PixelBar from '#lib/ui/PixelBar.svelte';
	import { partOf } from '#lib/ui/pixelBar.ts';
	import { onMount } from 'svelte';
	import { fade, slide } from 'svelte/transition';
	import { FolderInput, FolderOpen, RotateCcw } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import VaultNotice from '#lib/ui/storage/VaultNotice.svelte';
	import { folderName, solo } from '#lib/ui/storage/solo.svelte.ts';
	import { formatBytes, storage } from '#lib/ui/storage/storage.svelte.ts';

	let { onopen }: { onopen?: () => void } = $props();

	const info = $derived(storage.info);
	const plan = $derived(storage.plan);
	const progress = $derived(storage.progress);

	const progressText = $derived.by(() => {
		if (!progress) return '';
		if (storage.cancelling) return t('storage.stopping');
		if (progress.phase === 'copy') return t('storage.progressCopy', { done: formatBytes(progress.done), total: formatBytes(progress.total) });
		if (progress.phase === 'cleanup' || progress.phase === 'done') return t('storage.progressCleanup');
		return t('storage.progressPrepare');
	});

	onMount(() => {
		void storage.load();
	});
</script>

<section class="group">
	<h2 class="group__title">{t('storage.title')}</h2>
	<PixelSays>{info?.portable ? t('storage.pixelPortable', { folder: folderName(info.dataRoot) }) : t('storage.pixel')}</PixelSays>
	{#if info?.portableBlocked && !solo.state?.solo}
		<p class="muted">{t('storage.portableBlocked')}</p>
	{/if}

	{#if info}
		<div class="place">
			<span class="place__label">{t('storage.current')}</span>
			<span class="place__path" title={info.gamesRoot}>{info.gamesRoot}</span>
			{#if info.freeBytes !== null}
				<span class="place__free">{t('storage.free', { size: formatBytes(info.freeBytes) })}</span>
			{/if}
		</div>
	{/if}

	<div class="buttons">
		<button type="button" class="ui-btn" disabled={storage.locked || !info} onclick={() => storage.pickFolder()}>
			<FolderInput size={15} /> {t('storage.pick')}
		</button>
		{#if info && !info.isDefault}
			<button type="button" class="ui-btn" disabled={storage.locked} onclick={() => storage.prepareReset()} transition:fade={{ duration: 120 }}>
				<RotateCcw size={15} /> {t('storage.reset')}
			</button>
		{/if}
		{#if onopen}
			<button type="button" class="ui-btn" disabled={storage.moving} onclick={onopen}>
				<FolderOpen size={15} /> {t('folders.minecraft')}
			</button>
		{/if}
	</div>

	{#if storage.checking}
		<p class="muted status" transition:fade={{ duration: 120 }}><PixelRunner size={13} /> {t('storage.checking')}</p>
	{/if}

	{#if plan}
		<div class="plan" transition:slide={{ duration: 180 }}>
			<p class="plan__title">{plan.reset ? t('storage.planResetTitle') : t('storage.planTitle')}</p>
			<p class="plan__text">
				{t('storage.planText', { size: formatBytes(plan.needBytes), path: plan.target })}
				{#if plan.fast}
					{t('storage.planFast')}
				{:else if plan.freeBytes !== null && storage.enoughSpace}
					{t('storage.planFree', { size: formatBytes(plan.freeBytes) })}
				{/if}
			</p>
			{#if !storage.enoughSpace && plan.freeBytes !== null}
				<PixelSays>{t('storage.planNoSpace', { need: formatBytes(plan.needBytes), free: formatBytes(plan.freeBytes) })}</PixelSays>
			{/if}

			{#if progress}
				<div class="progress" transition:fade={{ duration: 120 }}>
					<PixelBar part={progress.phase === 'copy' ? partOf(storage.percent) : null} label={progressText} state={storage.cancelling ? 'paused' : 'run'} />
					<span class="muted">{progressText}</span>
					<span class="muted">{t('storage.keepOpen')}</span>
				</div>
			{/if}

			<div class="buttons">
				{#if storage.moving}
					<button type="button" class="ui-btn" disabled={storage.cancelling || progress?.phase === 'cleanup'} onclick={() => storage.cancel()}>
						{t('storage.stop')}
					</button>
				{:else}
					<button type="button" class="ui-btn ui-btn--accent" disabled={!storage.enoughSpace} onclick={() => storage.confirm()}>
						{t('storage.move')}
					</button>
					<button type="button" class="ui-btn" onclick={() => storage.dismissPlan()}>{t('common.cancel')}</button>
				{/if}
			</div>
		</div>
	{/if}

	{#if storage.notice}
		<p
			class="notice"
			class:notice--error={storage.notice.kind === 'error'}
			role={storage.notice.kind === 'error' ? 'alert' : 'status'}
			transition:fade={{ duration: 140 }}
		>
			{storage.notice.text}
		</p>
	{/if}

	<VaultNotice full />
</section>

<style>
	.group {
		padding: 6px 0 18px;
	}

	.group__title {
		margin: 0 0 8px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.muted {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.status {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.place {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		gap: 2px 10px;
		margin-top: 12px;
		padding: 10px 14px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		font-size: 13px;
	}

	.place__label {
		color: var(--ui-text-muted);
	}

	.place__path {
		overflow: hidden;
		color: var(--ui-text-strong);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.place__free {
		grid-column: 2;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.buttons {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		margin-top: 10px;
	}

	.plan {
		margin-top: 12px;
		padding: 12px 14px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.plan__title {
		margin: 0 0 4px;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
	}

	.plan__text {
		margin: 0 0 8px;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
		overflow-wrap: anywhere;
	}

	.progress {
		display: flex;
		flex-direction: column;
		gap: 2px;
		margin-top: 10px;
	}

	.notice {
		margin: 10px 0 0;
		color: var(--ui-text-soft);
		font-size: 12px;
		line-height: 1.5;
	}

	.notice--error {
		color: var(--ui-danger);
	}
</style>
