<script lang="ts">
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { FilesBrowser } from './FilesBrowser.svelte.ts';
	import FilesTable from './FilesTable.svelte';
	import FilesToolbar from './FilesToolbar.svelte';

	let { rowId, label, onexit }: { rowId: string; label: string; onexit: () => void } = $props();

	const browser = new FilesBrowser(
		() => rowId,
		() => onexit()
	);

	$effect(() => {
		void rowId;
		void browser.rel;
		void browser.load();
	});

	function onKey(e: KeyboardEvent) {
		const el = e.target as HTMLElement | null;
		if (el?.closest('input, textarea, [contenteditable="true"], [role="dialog"]')) return;
		if (e.key === 'Backspace' || (e.altKey && e.key === 'ArrowLeft')) {
			e.preventDefault();
			browser.back();
		}
	}

	function onMouse(e: MouseEvent) {
		if (e.button === 3) {
			e.preventDefault();
			browser.back();
		}
	}
</script>

<svelte:window onkeydown={onKey} onmouseup={onMouse} />

<div class="files">
	<FilesToolbar {browser} {label} />
	{#if browser.error}<div class="ui-error" role="alert">{browser.error}<ProxyFix text={browser.error} /></div>{/if}
	{#if browser.uploader.error}<div class="ui-error" role="alert">{browser.uploader.error}</div>{/if}
	{#if browser.uploader.renamed.length}<div class="upload">{t('browse.renamed', { names: browser.uploader.renamed.join(', ') })}</div>{/if}
	{#if browser.uploader.busy}<div class="upload">{t('browse.uploading', { name: browser.uploader.current, percent: browser.uploader.percent })}</div>{/if}
	<FilesTable {browser} {label} />
</div>

<style>
	.files {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 10px;
		min-height: 0;
	}

	.upload {
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
