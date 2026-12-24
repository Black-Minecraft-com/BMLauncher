<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { Check, Download, Play, RefreshCw, Trash2 } from '@lucide/svelte';
	import { tip } from '../tooltip';
	import type { CardState } from './types';
	import { projectAccent } from './accent';

	let {
		state,
		title,
		color = null,
		disabled = false,
		compact = false,
		installLabel,
		oninstall,
		onremove,
		onopen,
		onplay,
		playing = false
	}: {
		state: CardState;
		title: string;
		color?: number | null;
		disabled?: boolean;
		compact?: boolean;
		installLabel?: string;
		oninstall: () => void;
		onremove?: () => void;
		onopen?: () => void;
		onplay?: () => void;
		playing?: boolean;
	} = $props();

	const accent = $derived(projectAccent(color));
</script>

{#snippet remove()}
	{#if onremove}
		{#if compact}
			<button
				type="button"
				class="ui-icon-btn act__remove"
				aria-label={t('common.deleteName', { name: title })}
				use:tip={{ text: t('common.delete'), side: 'top' }}
				onclick={onremove}
			>
				<Trash2 size={15} />
			</button>
		{:else}
			<button type="button" class="act__remove act__remove--text" aria-label={t('common.deleteName', { name: title })} onclick={onremove}>
				<Trash2 size={14} /> {t('common.delete')}
			</button>
		{/if}
	{/if}
{/snippet}

<span class="act">
	{#if state === 'ready'}
		<button type="button" class="ui-btn" onclick={onopen}><Check size={15} /> {t('card.inInstances')}</button>
	{:else if state === 'installed'}
		<span class="act__done"><Check size={14} /> {t('card.inPack')}</span>
		{@render remove()}
		{#if onplay}
			<button
				type="button"
				class="ui-btn act__install"
				style:--act-bg={accent?.bg}
				style:--act-fg={accent?.fg}
				disabled={playing}
				onclick={onplay}
			>
				<Play size={15} /> {t('common.play')}
			</button>
		{/if}
	{:else if state === 'other'}
		<button
			type="button"
			class="ui-btn"
			disabled={disabled}
			use:tip={{ text: t('card.otherVersionTip'), side: 'top' }}
			onclick={oninstall}
		>
			<RefreshCw size={14} /> {t('card.changeVersion')}
		</button>
		{@render remove()}
	{:else}
		<button
			type="button"
			class="ui-btn act__install"
			style:--act-bg={accent?.bg}
			style:--act-fg={accent?.fg}
			disabled={disabled || state === 'busy'}
			onclick={oninstall}
		>
			{#if state === 'busy'}
				<PixelRunner size={15} /> {t('common.installing')}
			{:else}
				<Download size={15} /> {installLabel ?? t('common.install')}
			{/if}
		</button>
	{/if}
</span>

<style>
	.act {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}

	.act__done {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 6px 4px;
		color: var(--ui-accent);
		font-size: 13px;
		white-space: nowrap;
	}

	.act__install,
	.act__install:hover:not(:disabled) {
		padding: 7px 14px;
		border-radius: 10px;
		background-color: var(--act-bg, var(--ui-accent));
		color: var(--act-fg, var(--ui-on-accent));
		box-shadow: var(--ui-sticker-small);
		font-weight: 800;
		letter-spacing: -0.01em;
		white-space: nowrap;
		transition:
			filter 0.2s ease,
			transform 0.125s ease;
	}

	.act__install:hover:not(:disabled) {
		filter: brightness(1.08);
	}

	.act__remove--text {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 6px 8px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-muted);
		font: inherit;
		font-size: 13px;
		white-space: nowrap;
		cursor: pointer;
		transition: color 0.15s ease;
	}

	.act__remove:hover:not(:disabled) {
		color: var(--ui-danger);
	}
</style>
