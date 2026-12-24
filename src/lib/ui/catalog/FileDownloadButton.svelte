<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { AlertTriangle, Check, Download } from '@lucide/svelte';
	import { tip } from '../tooltip';
	import { fileDownloads } from './fileDownload.svelte.ts';

	let { versionId, fileName = null }: { versionId: string; fileName?: string | null } = $props();

	const state = $derived(fileDownloads.of(versionId));
	const text = $derived(
		state?.kind === 'busy'
			? t('versions.downloading')
			: state?.kind === 'done'
				? t('versions.downloaded', { name: state.name })
				: state?.kind === 'failed'
					? t('versions.downloadFailed', { error: state.error })
					: fileName
						? t('versions.downloadTipName', { name: fileName })
						: t('versions.downloadTip')
	);
</script>

<button
	type="button"
	class="ui-icon-btn file"
	class:file--done={state?.kind === 'done'}
	class:file--failed={state?.kind === 'failed'}
	aria-label={text}
	disabled={state?.kind === 'busy'}
	use:tip={{ text, side: 'top' }}
	onclick={() => fileDownloads.save(versionId)}
>
	{#if state?.kind === 'busy'}
		<PixelRunner size={15} />
	{:else if state?.kind === 'done'}
		<Check size={15} />
	{:else if state?.kind === 'failed'}
		<AlertTriangle size={15} />
	{:else}
		<Download size={15} />
	{/if}
</button>

<style>
	.file {
		flex-shrink: 0;
	}

	.file--done {
		color: var(--ui-accent);
	}

	.file--failed {
		color: var(--ui-danger);
	}
</style>
