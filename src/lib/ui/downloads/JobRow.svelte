<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { Pause } from '@lucide/svelte';
	import { tipWhenCut } from '../tooltip.ts';
	import NickText from '../NickText.svelte';
	import PixelBar from '../PixelBar.svelte';
	import { downloads } from './downloads.svelte.ts';
	import JobFace from './JobFace.svelte';
	import { fraction, type Job } from './types.ts';
	import { etaText, jobPlace, jobStage, jobTitle, sizeText } from './words.ts';

	let { job }: { job: Job } = $props();

	const look = $derived(job.kind === 'version' ? downloads.lookOf(job.title) : null);
	const title = $derived(look?.name ?? jobTitle(job));
	const place = $derived(look ? jobTitle(job) : jobPlace(job));
	const part = $derived(fraction(job));
	const facts = $derived(
		job.state === 'queued' ? [jobStage(job)] : [sizeText(job), etaText(downloads.etaOf(job))].filter(Boolean)
	);
</script>

<li class="job">
	<JobFace {job} />
	<div class="job__main">
		<div class="job__head">
			<span class="job__title" use:tipWhenCut={title}><NickText text={title} /></span>
			{#if part !== null && job.state === 'running'}<span class="job__percent">{Math.floor(part * 100)}%</span>{/if}
		</div>
		{#if place}<p class="job__place"><NickText text={place} /></p>{/if}
		{#if job.state !== 'queued'}
			<p class="job__stage" class:job__stage--fight={job.trouble}><NickText text={jobStage(job, downloads.now)} /></p>
			<PixelBar {part} label={title} state={job.paused || job.waiting || job.state === 'stopping' ? 'paused' : 'run'} />
		{/if}
		<div class="job__foot">
			<span class="job__facts">{facts.join(' · ')}</span>
			{#if job.paused}
				<button type="button" class="ui-btn ui-btn--accent job__cancel" aria-label={`${t('crate.resume')}: ${title}`} onclick={() => downloads.pause(job)}>{t('crate.resume')}</button>
			{:else if job.pausable}
				<button type="button" class="ui-btn job__cancel" aria-label={`${t('crate.pause')}: ${title}`} onclick={() => downloads.pause(job)}><Pause size={13} />{t('crate.pause')}</button>
			{/if}
			{#if job.cancelable}
				<button type="button" class="ui-btn job__cancel" aria-label={t('crate.cancelOf', { title })} onclick={() => downloads.cancel(job)}>{t('common.cancel')}</button>
			{:else if job.state === 'running'}
				<span class="job__sealed">{t('crate.sealed')}</span>
			{/if}
		</div>
	</div>
</li>

<style>
	.job {
		display: flex;
		gap: 12px;
		padding: 12px;
		border-radius: 12px;
		background: var(--ui-bg);
		box-shadow: var(--ui-glass);
	}

	.job__main {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.job__head {
		display: flex;
		align-items: baseline;
		gap: 8px;
	}

	.job__title {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 700;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.job__percent {
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.job__place,
	.job__stage {
		margin: 0;
		overflow-wrap: anywhere;
		font-size: 12px;
		line-height: 1.4;
	}

	.job__place {
		color: var(--ui-text-muted);
	}

	.job__stage {
		margin-bottom: 3px;
		color: var(--ui-text-soft);
	}

	.job__stage--fight {
		color: var(--ui-text-strong);
	}

	.job__foot {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
		min-height: 28px;
		margin-top: 4px;
	}

	.job__facts,
	.job__sealed {
		color: var(--ui-text-muted);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
	}

	.job__facts {
		flex: 1;
		min-width: 0;
	}

	.job__cancel {
		flex-shrink: 0;
		margin-right: 3px;
		padding: 4px 10px;
		font-size: 12px;
	}
</style>
