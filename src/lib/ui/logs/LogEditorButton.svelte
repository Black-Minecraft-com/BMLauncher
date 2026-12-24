<script lang="ts">
	import { SquarePen } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { LogEditor } from './logEditor.svelte.ts';
	import LogEditorPicker from './LogEditorPicker.svelte';

	let { rowId, source, ready, onerror }: { rowId: string; source: string | null; ready: boolean; onerror: (text: string | null) => void } = $props();

	const editor = new LogEditor();
	let choosing = $state(false);

	async function open() {
		if (source === null) return;
		const result = await editor.open(rowId, source);
		choosing = result === 'missing';
		onerror(result === 'failed' ? editor.error : null);
	}
</script>

<span class="wrap" use:tip={{ text: t(ready ? 'logs.editor.open' : 'logs.editor.noFile'), side: 'bottom' }}>
	<button type="button" class="ui-icon-btn" aria-label={t('logs.editor.open')} disabled={!ready || editor.busy} onclick={open}>
		<SquarePen size={15} />
	</button>
</span>

{#if choosing}
	<Modal title={t('logs.editor.missingTitle')} onclose={() => (choosing = false)} above>
		<LogEditorPicker {editor} />
		{#snippet actions()}
			<button type="button" class="ui-btn" onclick={() => (choosing = false)}>{t('common.cancel')}</button>
			<button type="button" class="ui-btn ui-btn--accent" disabled={editor.missing !== null || editor.busy} onclick={open}>{t('logs.editor.open')}</button>
		{/snippet}
	</Modal>
{/if}

<style>
	.wrap {
		display: inline-flex;
	}

	.wrap button:disabled {
		pointer-events: none;
	}
</style>
