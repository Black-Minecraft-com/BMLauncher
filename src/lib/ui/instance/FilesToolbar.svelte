<script lang="ts">
	import { ArrowLeft, ChevronRight, FolderOpen, RefreshCw, Search, Upload } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { FilesBrowser } from './FilesBrowser.svelte.ts';

	let { browser, label }: { browser: FilesBrowser; label: string } = $props();

	let picker = $state<HTMLInputElement | null>(null);

	function onPick(e: Event & { currentTarget: HTMLInputElement }) {
		const picked = [...(e.currentTarget.files ?? [])];
		e.currentTarget.value = '';
		void browser.receive(picked);
	}
</script>

<header class="bar">
	<button
		type="button"
		class="ui-icon-btn"
		data-pad-up
		aria-label={t('browse.back')}
		use:tip={{ text: browser.path.length ? t('browse.upTip') : t('browse.backTip'), side: 'bottom' }}
		onclick={() => browser.back()}
	>
		<ArrowLeft size={17} />
	</button>
	<nav class="crumbs" aria-label={t('browse.path')}>
		<button type="button" class="crumb crumb--root" class:crumb--here={!browser.path.length} onclick={() => browser.go([])}>
			{label}
		</button>
		{#each browser.path as seg, i (i)}
			<ChevronRight size={14} class="crumb__sep" />
			<button type="button" class="crumb" class:crumb--here={i === browser.path.length - 1} onclick={() => browser.go(browser.path.slice(0, i + 1))}>
				{seg}
			</button>
		{/each}
	</nav>
	<button type="button" class="ui-icon-btn" aria-label={t('browse.refresh')} use:tip={{ text: t('browse.refresh'), side: 'bottom' }} onclick={() => browser.load()}>
		<RefreshCw size={15} class={browser.loading ? 'spin' : ''} />
	</button>
	<label class="find">
		<Search size={14} />
		<input class="find__input" type="search" aria-label={t('browse.search')} placeholder={t('browse.search')} bind:value={browser.query} />
	</label>
	<button type="button" class="ui-btn" disabled={browser.uploader.busy} onclick={() => picker?.click()}>
		<Upload size={15} /> {t('browse.upload')}
	</button>
	<input class="picker" type="file" multiple bind:this={picker} onchange={onPick} tabindex="-1" aria-hidden="true" />
	<button type="button" class="ui-btn" onclick={() => browser.reveal()} use:tip={{ text: t('browse.explorerTip'), side: 'bottom' }}>
		<FolderOpen size={15} /> {t('browse.explorer')}
	</button>
</header>

<style>
	.bar {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
	}

	.crumbs {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 2px;
		min-width: 0;
		overflow: hidden;
	}

	.crumbs :global(.crumb__sep) {
		flex-shrink: 0;
		color: var(--ui-text-muted);
	}

	.crumb {
		min-width: 0;
		max-width: 240px;
		padding: 5px 8px;
		overflow: hidden;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		text-overflow: ellipsis;
		white-space: nowrap;
		cursor: pointer;
	}

	.crumb--root {
		flex-shrink: 0;
		font-weight: 600;
	}

	.crumb:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.crumb--here,
	.crumb--here:hover {
		background: transparent;
		color: var(--ui-text-strong);
		cursor: default;
	}

	.find {
		display: flex;
		align-items: center;
		gap: 6px;
		width: 180px;
		padding: 0 10px;
		border-radius: 10px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
	}

	.find__input {
		flex: 1;
		min-width: 0;
		padding: 7px 0;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
	}

	.picker {
		display: none;
	}
</style>
