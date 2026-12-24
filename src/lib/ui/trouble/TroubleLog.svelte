<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { errorText } from '../home/describe.ts';
	import LogEditorButton from '../logs/LogEditorButton.svelte';
	import { ERROR, FATAL } from '../logs/logDoc.ts';
	import NickText from '../NickText.svelte';
	import type { LogLine } from './doctorText.ts';

	let { rowId, lines }: { rowId: string | null; lines: LogLine[] | null } = $props();

	const TAIL = 60;

	let own = $state<LogLine[]>([]);
	let error = $state<string | null>(null);
	const shown = $derived(lines ?? own);

	onMount(() => {
		if (!lines) void readLauncherLog();
	});

	async function readLauncherLog() {
		try {
			const { text, levels } = await invoke<{ text: string; levels: string }>('launcher_log_read');
			const all = text.split('\n').map((line, i) => {
				const level = levels.charCodeAt(i) - 48;
				return { text: line, hot: level >= ERROR && level <= FATAL };
			});
			own = all.filter((l) => l.text.trim()).slice(-TAIL);
		} catch (e) {
			error = errorText(e);
		}
	}
</script>

<section class="log">
	<div class="log__head">
		<span>{t('trouble.logNote')}</span>
		<LogEditorButton rowId={rowId ?? ''} source={lines ? 'live' : 'launcher'} ready onerror={(text) => (error = text)} />
	</div>
	{#if error}<div class="ui-error" role="alert">{error}</div>{/if}
	{#if shown.length}
		<div class="log__lines" role="log" aria-label={t('trouble.logNote')}>
			{#each shown as line, i (i)}<div class="log__line" class:log__line--hot={line.hot}><NickText text={line.text || ' '} /></div>{/each}
		</div>
	{:else if !error}
		<p class="log__empty">{t('trouble.logEmpty')}</p>
	{/if}
</section>

<style>
	.log {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 8px;
	}

	.log__head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		color: var(--ui-text-muted);
	}

	.log__lines {
		max-height: 260px;
		padding: 10px 0;
		overflow: auto;
		border-radius: var(--ui-radius);
		background: var(--ui-bg);
		font-family: ui-monospace, Consolas, monospace;
		font-size: 12px;
		line-height: 1.5;
	}

	.log__line {
		padding: 0 12px;
		overflow-wrap: anywhere;
		white-space: pre-wrap;
	}

	.log__line--hot {
		background: color-mix(in srgb, var(--ui-danger) 18%, transparent);
		color: var(--ui-text-strong);
		font-weight: 600;
	}

	.log__empty {
		margin: 0;
	}
</style>
