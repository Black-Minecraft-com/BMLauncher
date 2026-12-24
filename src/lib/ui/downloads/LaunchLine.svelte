<script lang="ts">
	import { X } from '@lucide/svelte';
	import { slide } from 'svelte/transition';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import type { GameLauncher } from '../launch.svelte.ts';
	import NickText from '../NickText.svelte';
	import ProxyFix from '../ProxyFix.svelte';
	import PixelBar from '../PixelBar.svelte';
	import { downloads } from './downloads.svelte.ts';
	import { launchWords, shownInCrate } from './launchStage.ts';
	import { jobStage } from './words.ts';

	let { launcher }: { launcher: GameLauncher } = $props();

	const job = $derived(launcher.job);
	const note = $derived(launcher.note);
	const text = $derived.by(() => {
		if (!launcher.busy) return note?.text ?? '';
		if (!job) return t('progress.preparingLaunch');
		if (shownInCrate(job)) return '';
		if (job.state !== 'running' || job.waiting || job.trouble) return jobStage(job, downloads.now);
		const { key, params } = launchWords(job);
		return t(key, params);
	});

	$effect(() => {
		if (job?.extras.length) launcher.broughtBack(job.extras);
	});

	function openLog() {
		void invoke('launcher_open_log_folder').catch(() => undefined);
	}
</script>

{#if text}
	<section class="line" class:line--bad={note?.bad} role={note?.bad ? 'alert' : 'status'} transition:slide={{ duration: 160 }}>
		<div class="line__row">
			<span class="line__text"><NickText {text} /></span>
			{#if job?.cancelable}
				<button type="button" class="ui-btn line__btn" onclick={() => downloads.cancel(job)}>{t('common.cancel')}</button>
			{:else if note?.bad}
				<button type="button" class="ui-btn line__btn" onclick={openLog}>{t('progress.openLog')}</button>
				<button type="button" class="ui-icon-btn" aria-label={t('common.close')} onclick={() => launcher.hush()}><X size={15} /></button>
			{/if}
		</div>
		{#if launcher.busy}<PixelBar part={null} label={text} state={job?.waiting ? 'paused' : 'run'} />{/if}
		{#if note?.bad}<ProxyFix text={note.text} />{/if}
	</section>
{/if}

<style>
	.line {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin: 6px 0;
		padding: 10px 14px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.line__row {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.line__text {
		flex: 1;
		min-width: 0;
		overflow-wrap: anywhere;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.4;
	}

	.line--bad .line__text {
		color: var(--ui-danger);
	}

	.line__btn {
		flex-shrink: 0;
		padding: 5px 11px;
		font-size: 12px;
	}
</style>
