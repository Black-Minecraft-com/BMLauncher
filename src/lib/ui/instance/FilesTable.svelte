<script lang="ts">
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import type { InstanceBrowseEntryDto } from '#lib/packages/instances/index.ts';
	import { iconFor } from './fileIcon.ts';
	import type { FilesBrowser } from './FilesBrowser.svelte.ts';
	import { formatSize, formatTime } from './filesFormat.ts';

	let { browser, label }: { browser: FilesBrowser; label: string } = $props();

	let list = $state<HTMLElement | null>(null);
	let dragging = $state(false);

	$effect(() => {
		void browser.entries;
		list?.scrollTo({ top: 0 });
	});

	function hasFiles(e: DragEvent): boolean {
		return !!e.dataTransfer?.types.includes('Files');
	}

	function onDragOver(e: DragEvent) {
		if (!hasFiles(e)) return;
		e.preventDefault();
		dragging = true;
	}

	function onDrop(e: DragEvent) {
		if (!hasFiles(e)) return;
		e.preventDefault();
		dragging = false;
		void browser.receive([...(e.dataTransfer?.files ?? [])].filter((f) => f.size > 0 || f.type !== ''));
	}

	function onRowKey(ev: KeyboardEvent, entry: InstanceBrowseEntryDto) {
		if (ev.key === 'Enter' && !entry.isDir) void browser.openFile(entry);
	}
</script>

<div class="box ui-glass" class:box--drop={dragging} role="region" aria-label={label} ondragover={onDragOver} ondragleave={() => (dragging = false)} ondrop={onDrop}>
	<div class="row row--head" aria-hidden="true">
		<span>{t('browse.name')}</span>
		<span class="num">{t('browse.size')}</span>
		<span class="num">{t('browse.modified')}</span>
	</div>
	<div class="list" bind:this={list} class:list--dim={browser.loading && browser.entries.length > 0}>
		{#if !browser.loading && browser.shown.length === 0 && !browser.error}
			<p class="empty">{browser.entries.length === 0 ? t('browse.empty') : t('common.nothingFound')}</p>
		{/if}
		{#each browser.shown as e (e.name)}
			{@const Icon = iconFor(e)}
			<button type="button" class="row" class:row--dir={e.isDir} onclick={() => browser.open(e)} ondblclick={() => browser.openFile(e)} onkeydown={(ev) => onRowKey(ev, e)}>
				<span class="name">
					<Icon size={16} class={e.isDir ? 'ico ico--dir' : 'ico'} />
					<span class="name__text">{e.name}</span>
				</span>
				<span class="num">{e.isDir ? '' : formatSize(e.size)}</span>
				<span class="num num--muted">{formatTime(e.modified, intlTag())}</span>
			</button>
		{/each}
	</div>
	<footer class="foot">
		<span>{t('browse.summary', { dirs: browser.dirs, files: browser.files })}{browser.files ? ` · ${formatSize(browser.totalSize)}` : ''}</span>
		<span class="foot__hint">{t('browse.hint')}</span>
	</footer>
</div>

<style>
	.box--drop {
		box-shadow: inset 0 0 0 2px var(--ui-text-muted);
	}

	.box {
		display: flex;
		flex: 1;
		flex-direction: column;
		min-height: 0;
		overflow: hidden;
		border-radius: var(--ui-radius-lg);
	}

	.list {
		flex: 1;
		min-height: 0;
		padding: 4px 6px;
		overflow-y: auto;
		transition: opacity 0.15s ease;
	}

	.list--dim {
		opacity: 0.6;
	}

	.row {
		display: grid;
		grid-template-columns: minmax(0, 1fr) 90px 140px;
		align-items: center;
		gap: 12px;
		width: 100%;
		padding: 7px 10px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: default;
	}

	.row--dir {
		cursor: pointer;
	}

	.row:not(.row--head):hover {
		background: var(--ui-surface-hover);
	}

	.row:focus,
	.row:focus-visible {
		outline: none;
	}

	.row:focus-visible {
		background: var(--ui-surface-hover);
	}

	.row--head {
		flex-shrink: 0;
		width: auto;
		padding: 10px 16px 6px;
		color: var(--ui-text-muted);
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
	}

	.name {
		display: flex;
		align-items: center;
		gap: 10px;
		min-width: 0;
	}

	.name :global(.ico) {
		flex-shrink: 0;
		color: var(--ui-text-muted);
	}

	.name :global(.ico--dir) {
		color: var(--ui-accent);
	}

	.name__text {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.row--dir .name__text {
		color: var(--ui-text-strong);
	}

	.num {
		text-align: right;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.num--muted {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.foot {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 12px;
		padding: 8px 16px 10px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.foot__hint {
		margin-left: auto;
	}

	.empty {
		margin: 0;
		padding: 24px;
		color: var(--ui-text-muted);
		font-size: 13px;
		text-align: center;
	}
</style>
