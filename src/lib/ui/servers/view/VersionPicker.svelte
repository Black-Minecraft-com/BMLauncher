<script lang="ts">
	import { fade } from 'svelte/transition';
	import { Check, ChevronDown } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { isVersionInstalled, pickServerVersion } from '../serverPlay.svelte';
	import type { ServerPage } from './serverPage.svelte.ts';

	let { page, version, blocked, open = $bindable() }: { page: ServerPage; version: string; blocked: boolean; open: boolean } = $props();

	let root = $state<HTMLElement | null>(null);

	function choose(v: string) {
		pickServerVersion(page.server, v);
		open = false;
	}

	function onPointer(e: PointerEvent) {
		if (open && root && !root.contains(e.target as Node)) open = false;
	}
</script>

<svelte:window onpointerdown={onPointer} />

<div class="pick" bind:this={root}>
	<button
		type="button"
		class="play__note play__note--pick"
		aria-haspopup="menu"
		aria-expanded={open}
		disabled={blocked}
		onclick={() => (open = !open)}
	>
		{t('servers.play.onVersion', { version })}
		<ChevronDown size={13} class="pick__chev" />
	</button>
	{#if open}
		<div class="pick__panel" role="menu" transition:fade={{ duration: 100 }}>
			<span class="pick__caption">{t('servers.play.pickVersion')}</span>
			{#each page.versions as v (v)}
				<button type="button" class="pick__item" class:pick__item--on={v === version} role="menuitem" onclick={() => choose(v)}>
					<span class="pick__name">{v}</span>
					{#if isVersionInstalled(v)}<span class="pick__have">{t('servers.play.installed')}</span>{/if}
					{#if v === version}<Check size={14} class="pick__check" />{/if}
				</button>
			{/each}
		</div>
	{/if}
</div>

<style>
	.play__note {
		align-self: center;
		padding: 4px 10px;
		border-radius: 999px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		color: var(--ui-text-soft);
		font-size: 12px;
		text-align: center;
		backdrop-filter: blur(8px);
	}

	.pick {
		position: relative;
		display: flex;
		justify-content: center;
	}

	.play__note--pick {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding-right: 7px;
		border: 0;
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.play__note--pick:hover:not(:disabled) {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.play__note--pick:disabled {
		cursor: default;
		opacity: 0.6;
	}

	.play__note--pick :global(.pick__chev) {
		transition: transform 0.15s ease;
	}

	.play__note--pick[aria-expanded='true'] :global(.pick__chev) {
		transform: rotate(180deg);
	}

	.pick__panel {
		position: absolute;
		top: calc(100% + 6px);
		left: 50%;
		z-index: 30;
		display: flex;
		flex-direction: column;
		width: 210px;
		max-height: 280px;
		padding: 4px;
		overflow-y: auto;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-pop-shadow);
		transform: translateX(-50%);
		scrollbar-width: none;
	}

	.pick__caption {
		padding: 5px 10px 4px;
		color: var(--ui-text-muted);
		font-size: 11px;
	}

	.pick__item {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		padding: 7px 10px;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
	}

	.pick__item:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.pick__item--on {
		color: var(--ui-accent);
		font-weight: 600;
	}

	.pick__name {
		flex: 1;
	}

	.pick__have {
		color: var(--ui-text-muted);
		font-size: 11px;
		font-weight: 400;
	}

	.pick__item :global(.pick__check) {
		color: var(--ui-accent);
	}
</style>
