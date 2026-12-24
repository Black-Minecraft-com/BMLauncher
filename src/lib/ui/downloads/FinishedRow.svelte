<script lang="ts">
	import { Folder, SlidersHorizontal, X } from '@lucide/svelte';
	import { backendText } from '#lib/i18n/backend.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { describeVersion, displayName } from '../home/describe.ts';
	import { tip, tipWhenCut } from '../tooltip.ts';
	import NickText from '../NickText.svelte';
	import ProxyFix from '../ProxyFix.svelte';
	import { downloads } from './downloads.svelte.ts';
	import { finishedAction, openPlace, openThing } from './finishedAction.ts';
	import JobFace from './JobFace.svelte';
	import type { Job } from './types.ts';
	import { jobPlace, jobTitle, say } from './words.ts';

	let { job }: { job: Job } = $props();

	const bad = $derived(job.state === 'failed');
	const row = $derived(bad ? null : downloads.rowOf(job));
	const made = $derived(row && downloads.madeBy(job) ? row : null);
	const title = $derived(made ? displayName(made) : jobTitle(job));
	const place = $derived(made ? describeVersion(made.sourceVersionId) : jobPlace(job));
	const action = $derived(bad ? null : finishedAction(job));
	const error = $derived(job.error ? backendText(job.error) : '');

	function openLog() {
		void invoke('launcher_open_log_folder').catch(() => undefined);
	}
</script>

<li class="done">
	<JobFace {job} {bad} />
	<div class="done__main">
		{#if row}
			{@const target = row}
			<button type="button" class="done__title done__title--open" use:tipWhenCut={title} onclick={() => openThing(target, job)}><NickText text={title} /></button>
		{:else}
			<span class="done__title" use:tipWhenCut={title}><NickText text={title} /></span>
		{/if}
		{#if place}<p class="done__place"><NickText text={place} /></p>{/if}
		{#if bad}
			<p class="done__error" role="alert"><NickText text={error} /></p>
			<ProxyFix text={error} />
			<div class="done__actions">
				{#if job.canRetry}
					<button type="button" class="ui-btn ui-btn--accent done__btn" onclick={() => downloads.retry(job)}>{t('common.retry')}</button>
				{/if}
				<button type="button" class="ui-btn done__btn" onclick={openLog}>{t('progress.openLog')}</button>
			</div>
		{:else}
			{#if job.extras.length}<p class="done__place"><NickText text={t('crate.extras', { names: job.extras.join(', ') })} /></p>{/if}
			{#if job.warn}<p class="done__place"><NickText text={say(job.warn)} /></p>{/if}
		{/if}
	</div>
	{#if row && action?.main}
		{@const target = row}
		<button type="button" class="ui-icon-btn done__tune" aria-label={`${t('home.openInstance')}: ${title}`} use:tip={t('home.openInstance')} onclick={() => openThing(target, job)}><SlidersHorizontal size={15} /></button>
	{/if}
	{#if row && !bad}
		{@const target = row}
		<button type="button" class="ui-icon-btn done__tune" aria-label={`${t('common.openFolder')}: ${title}`} use:tip={t('common.openFolder')} onclick={() => openPlace(target, job)}><Folder size={15} /></button>
	{/if}
	{#if action}
		<button type="button" class="ui-btn done__btn" class:ui-btn--accent={action.main} onclick={action.go}>{action.text}</button>
	{/if}
	<button type="button" class="ui-icon-btn done__x" aria-label={t('crate.forget', { title })} use:tip={t('crate.forget', { title })} onclick={() => downloads.forget(job)}><X size={14} /></button>
</li>

<style>
	.done {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 7px 4px;
	}

	.done:has(.done__error) {
		align-items: flex-start;
	}

	.done__main {
		flex: 1;
		min-width: 0;
	}

	.done__title {
		display: block;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.done__title--open {
		max-width: 100%;
		padding: 0;
		border: 0;
		background: none;
		font-family: inherit;
		text-align: left;
		cursor: pointer;
	}

	.done__title--open:hover {
		color: var(--ui-accent);
	}

	.done__title--open:focus-visible {
		outline: 2px solid var(--ui-accent);
		outline-offset: 2px;
		border-radius: 4px;
	}

	.done__place,
	.done__error {
		margin: 1px 0 0;
		overflow-wrap: anywhere;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.4;
	}

	.done__error {
		color: var(--ui-danger);
	}

	.done__actions {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
		margin: 8px 0 4px 3px;
	}

	.done__btn {
		flex-shrink: 0;
		padding: 5px 11px;
		font-size: 12px;
	}

	.done__tune {
		width: 30px;
		height: 30px;
		flex-shrink: 0;
	}

	.done__x {
		width: 26px;
		height: 26px;
		flex-shrink: 0;
	}
</style>
