<script lang="ts">
	import { Check, Copy, Folder } from '@lucide/svelte';
	import { backendText } from '#lib/i18n/backend.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '../Modal.svelte';
	import { APP_NAME } from '../nav.ts';
	import NickText from '../NickText.svelte';
	import { MAC, WINDOWS } from '../platform.ts';
	import { formatBytes } from '../storage/storage.svelte.ts';
	import { plainNicks } from '../streamer.svelte.ts';
	import { downloads } from './downloads.svelte.ts';
	import { openPlace } from './finishedAction.ts';
	import type { Job } from './types.ts';
	import { jobPlace, jobTitle, say, speedText, tookText, whenText, withoutUser } from './words.ts';

	let { job, onclose }: { job: Job; onclose: () => void } = $props();

	let copied = $state(false);

	const row = $derived(job.state === 'failed' ? null : downloads.rowOf(job));
	const end = $derived(job.finishedAt ?? job.startedAt);
	const took = $derived(end - job.startedAt);
	const error = $derived(job.error ? backendText(job.error) : '');
	const facts = $derived(
		[
			[t('crate.info.started'), whenText(job.startedAt)],
			[t('crate.info.took'), tookText(took)],
			[t('crate.info.size'), job.bytes > 0 ? formatBytes(job.bytes) : ''],
			[t('crate.info.speed'), took > 1000 ? speedText((job.bytes / took) * 1000) : ''],
			[t('crate.info.breaks'), job.breaks ? String(job.breaks) : ''],
			[t('crate.info.extras'), job.extras.join(', ')]
		].filter(([, value]) => value)
	);
	const steps = $derived((job.steps ?? []).map((s, i, all) => ({ text: say(s.words), took: tookText((all[i + 1]?.at ?? end) - s.at) })));

	function report(): string {
		const os = WINDOWS ? 'Windows' : MAC ? 'macOS' : 'Linux';
		const lines = [
			`${APP_NAME} ${__APP_VERSION__}, ${os}`,
			[jobTitle(job), jobPlace(job)].filter(Boolean).join(' · '),
			`${job.kind}: ${job.state}`,
			...facts.map(([name, value]) => `${name}: ${value}`),
			...(job.error ? ['', job.error] : []),
			'',
			...steps.map((s) => `${s.text} (${s.took})`)
		];
		return withoutUser(plainNicks(lines.join('\n')));
	}

	async function copy() {
		copied = await navigator.clipboard.writeText(report()).then(() => true, () => false);
	}
</script>

<Modal title={jobTitle(job)} {onclose} wide outside>
	{#if jobPlace(job)}<p class="place"><NickText text={jobPlace(job)} /></p>{/if}
	{#if error}<p class="error"><NickText text={error} /></p>{/if}
	<dl>
		{#each facts as [name, value] (name)}
			<dt>{name}</dt>
			<dd>{value}</dd>
		{/each}
	</dl>
	{#if steps.length}
		<h3>{t('crate.info.steps')}</h3>
		<ol>
			{#each steps as step, i (i)}
				<li><span><NickText text={step.text} /></span><b>{step.took}</b></li>
			{/each}
		</ol>
	{/if}
	{#snippet actions()}
		{#if row}
			{@const target = row}
			<button type="button" class="ui-btn" onclick={() => openPlace(target, job)}><Folder size={15} />{t('common.openFolder')}</button>
		{/if}
		<button type="button" class="ui-btn" onclick={copy}>
			{#if copied}<Check size={15} />{t('crate.info.copied')}{:else}<Copy size={15} />{t('crate.info.copy')}{/if}
		</button>
	{/snippet}
</Modal>

<style>
	.place,
	.error {
		margin: -8px 0 0;
		color: var(--ui-text-muted);
	}

	.error {
		margin: 0;
		color: var(--ui-danger);
		overflow-wrap: anywhere;
	}

	dl {
		display: grid;
		grid-template-columns: max-content 1fr;
		gap: 6px 22px;
		margin: 0;
	}

	dt {
		color: var(--ui-text-muted);
	}

	dd {
		margin: 0;
		color: var(--ui-text-strong);
		overflow-wrap: anywhere;
	}

	h3 {
		margin: 6px 0 0;
		color: var(--ui-text-strong);
		font-size: 14px;
	}

	ol {
		display: flex;
		flex-direction: column;
		gap: 5px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		justify-content: space-between;
		gap: 18px;
	}

	li span {
		min-width: 0;
		overflow-wrap: anywhere;
	}

	li b {
		flex-shrink: 0;
		color: var(--ui-text-muted);
		font-weight: 500;
	}
</style>
