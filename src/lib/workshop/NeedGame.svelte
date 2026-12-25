<script lang="ts">
	import { untrack } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import { createDialog } from '#lib/ui/create/createDialog.svelte.ts';
	import { downloads } from '#lib/ui/downloads/downloads.svelte.ts';
	import { fraction } from '#lib/ui/downloads/types.ts';
	import { etaText, jobStage, jobTitle, sizeText } from '#lib/ui/downloads/words.ts';
	import { library } from '#lib/ui/library.svelte.ts';
	import PixelBar from '#lib/ui/PixelBar.svelte';
	import { brings } from './needGame.ts';

	let { text, from, failed, onopen }: { text: string; from: string; failed: boolean; onopen: () => void } = $props();

	const job = $derived(downloads.live((j) => brings(j, from)));
	const part = $derived(job && fraction(job));
	const old = $derived(library.rows.some((r) => r.kind === 'primary'));
	const facts = $derived(job && job.state !== 'queued' ? [sizeText(job), etaText(downloads.etaOf(job))].filter(Boolean).join(' · ') : '');
	const still = $derived(!!job && (job.paused || job.waiting || job.state !== 'running'));

	let waited = false;

	$effect(() => {
		if (job) waited = true;
		else if (waited) {
			waited = false;
			untrack(onopen);
		}
	});
</script>

<div class="need">
	{#if job}
		<Pixel size={150} follow pet />
		<h2 role="status">{t(job.paused ? 'banners.noVersion' : 'workshop.need.coming')}</h2>
		<p>{job.paused ? jobStage(job) : t('workshop.need.comingText')}</p>
		<div class="way">
			<div class="line">
				<b>{jobTitle(job)}</b>
				{#if part !== null}<b>{Math.floor(part * 100)}%</b>{/if}
			</div>
			<PixelBar {part} label={jobTitle(job)} state={still ? 'paused' : 'run'} />
			{#if !job.paused}<div class="line line--soft"><span>{jobStage(job, downloads.now)}</span><span>{facts}</span></div>{/if}
		</div>
		{#if job.paused}
			<button type="button" class="ui-btn ui-btn--accent big" onclick={() => void downloads.pause(job)}>{t('crate.resume')}</button>
		{/if}
	{:else if failed}
		<button type="button" class="ui-btn big" onclick={onopen}>{t('common.retry')}</button>
	{:else}
		<Pixel size={150} follow pet />
		<h2>{t(old ? 'workshop.need.old' : 'banners.noVersion')}</h2>
		<p>{old ? t('workshop.need.oldText', { from }) : text}</p>
		<button type="button" class="ui-btn ui-btn--accent big" onclick={() => createDialog.show()}>{t('banners.install')}</button>
	{/if}
</div>

<style>
	.need {
		display: flex;
		flex: 1;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 12px;
		text-align: center;
	}

	h2 {
		margin: 6px 0 0;
		color: var(--ui-text-strong);
		font: 800 22px/1.3 var(--ui-head);
	}

	p {
		max-width: 420px;
		margin: 0 0 6px;
		color: var(--ui-text-soft);
		font-size: 14px;
		line-height: 1.55;
	}

	.big {
		height: 42px;
		padding: 0 20px;
		font-weight: 800;
	}

	.way {
		display: grid;
		gap: 8px;
		width: min(380px, 100%);
		padding: 14px 16px;
		border-radius: 14px;
		background: var(--ui-bg);
		box-shadow: var(--ui-glass);
	}

	.line {
		display: flex;
		justify-content: space-between;
		gap: 12px;
		color: var(--ui-text-strong);
		font-size: 14px;
		text-align: left;
	}

	.line--soft {
		min-height: 17px;
		color: var(--ui-text-soft);
		font-size: 12.5px;
		font-variant-numeric: tabular-nums;
	}
</style>
