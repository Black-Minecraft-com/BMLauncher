<script lang="ts">
	import { Bug, Check, Copy, ExternalLink, Lightbulb } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { ASK } from '#lib/ui/report/reportLink.ts';
	import WriteUs from '#lib/ui/report/WriteUs.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import AboutBlock from './AboutBlock.svelte';
	import type { LogReport } from './logReport.svelte.ts';

	let { log }: { log: LogReport } = $props();

	const report = $derived(log.current);
</script>

<AboutBlock title={t('about.bug.title')}>
	<PixelSays>{t('about.bug.pixel')}</PixelSays>
	<div class="bug">
		<div class="bug__row">
			<button type="button" class="ui-btn" class:ui-btn--accent={report.state !== 'done'} disabled={report.state === 'sending'} onclick={() => log.send()}>
				<Bug size={16} />{t(report.state === 'sending' ? 'about.bug.sending' : 'about.bug.send')}
			</button>
			<button type="button" class="ui-btn" onclick={() => openExternal(ASK)}><Lightbulb size={16} />{t('report.ask')}</button>
		</div>
		{#if report.state === 'done'}
			<div class="bug__done">
				<input class="ui-input bug__url" readonly value={report.url} onfocus={(e) => e.currentTarget.select()} />
				<button type="button" class="ui-btn" use:tip={t('about.bug.copy')} aria-label={t('about.bug.copy')} onclick={() => log.copyAgain()}>
					{#if report.copied}<Check size={16} />{:else}<Copy size={16} />{/if}
				</button>
				<button type="button" class="ui-btn" use:tip={t('about.bug.open')} aria-label={t('about.bug.open')} onclick={() => report.state === 'done' && openExternal(report.url)}>
					<ExternalLink size={16} />
				</button>
			</div>
			<p class="bug__note">{t(report.copied ? 'about.bug.copied' : 'about.bug.ready')}</p>
			<WriteUs log={report.url} />
		{:else if report.state === 'error'}
			<p class="bug__error">{report.text}</p>
		{/if}
	</div>
</AboutBlock>

<style>
	.bug {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 10px;
	}

	.bug .ui-btn {
		display: inline-flex;
		align-items: center;
		gap: 7px;
	}

	.bug__row {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.bug__done {
		display: flex;
		gap: 8px;
		width: 100%;
		max-width: 520px;
	}

	.bug__url {
		flex: 1;
		min-width: 0;
	}

	.bug__note {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.bug__error {
		margin: 0;
		color: var(--ui-danger);
		font-size: 13px;
	}
</style>
