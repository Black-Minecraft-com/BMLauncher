<script lang="ts">
	import type { Snippet } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { Ban, ChevronDown } from '@lucide/svelte';
	import { tip } from '../tooltip';

	let {
		label,
		icon = '',
		lead,
		selected = false,
		excluded = false,
		strike = true,
		partial = false,
		oninclude,
		onexclude,
		open,
		onopen
	}: {
		label: string;
		icon?: string;
		lead?: Snippet;
		selected?: boolean;
		excluded?: boolean;
		strike?: boolean;
		partial?: boolean;
		oninclude: () => void;
		onexclude?: () => void;
		open?: boolean;
		onopen?: () => void;
	} = $props();
</script>

<div class="chip" class:chip--on={selected} class:chip--off={excluded} class:chip--partial={partial && !selected && !excluded}>
	<button type="button" class="chip__main" aria-pressed={selected || excluded} onclick={oninclude}>
		{#if lead}
			<span class="chip__icon">{@render lead()}</span>
		{:else if icon}
			<span class="chip__icon">{@html icon}</span>
		{/if}
		<span class="chip__label" class:chip__label--strike={excluded && strike}>{label}</span>
	</button>
	{#if onexclude}
		<button
			type="button"
			class="chip__side chip__side--ban"
			aria-pressed={excluded}
			aria-label={t('filter.excludeName', { name: label })}
			use:tip={{ text: excluded ? t('filter.unexclude') : t('filter.exclude'), side: 'top' }}
			onclick={onexclude}
		>
			<Ban size={14} />
		</button>
	{/if}
	{#if onopen}
		<button
			type="button"
			class="chip__side"
			aria-expanded={open}
			aria-label={t('filter.details')}
			use:tip={{ text: t('filter.details'), side: 'top' }}
			onclick={onopen}
		>
			<ChevronDown size={14} class={open ? 'chip__chev chip__chev--open' : 'chip__chev'} />
		</button>
	{/if}
</div>

<style>
	.chip {
		display: inline-flex;
		align-items: stretch;
		max-width: 100%;
		height: 28px;
		overflow: hidden;
		border-radius: 9px;
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-text-soft);
		font-size: 13px;
		font-weight: 600;
		transition:
			background-color 0.15s ease,
			color 0.15s ease;
	}

	.chip--on {
		background: color-mix(in srgb, var(--ui-accent) 22%, var(--ui-chip));
		color: var(--ui-text-strong);
	}

	.chip--off {
		background: color-mix(in srgb, var(--ui-danger) 16%, var(--ui-chip));
		color: var(--ui-danger);
	}

	.chip--partial {
		color: var(--ui-text-strong);
	}

	.chip__main,
	.chip__side {
		display: inline-flex;
		align-items: center;
		border: 0;
		background: transparent;
		color: inherit;
		font: inherit;
		cursor: pointer;
		transition:
			background-color 0.12s ease,
			color 0.12s ease;
	}

	.chip__main {
		gap: 6px;
		min-width: 0;
		padding: 0 9px;
	}

	.chip:not(.chip--on):not(.chip--off) .chip__main:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.chip__side {
		flex-shrink: 0;
		padding: 0 7px;
		box-shadow: inset 1px 0 0 color-mix(in srgb, var(--ui-text-muted) 22%, transparent);
		color: var(--ui-text-muted);
	}

	.chip__side:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.chip__side--ban:hover,
	.chip--off .chip__side--ban {
		color: var(--ui-danger);
	}

	.chip--off .chip__side--ban:hover {
		background: color-mix(in srgb, var(--ui-danger) 12%, transparent);
	}

	.chip__icon {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		width: 15px;
		height: 15px;
	}

	.chip--on .chip__icon,
	.chip--partial .chip__icon {
		color: var(--ui-accent);
	}

	.chip__icon :global(img) {
		width: 100%;
		height: 100%;
		object-fit: contain;
		border-radius: 3px;
	}

	.chip__icon :global(svg) {
		width: 100%;
		height: 100%;
	}

	.chip__label {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.chip__label--strike {
		text-decoration: line-through;
		text-decoration-color: color-mix(in srgb, var(--ui-danger) 60%, transparent);
	}

	.chip__side :global(.chip__chev) {
		transition: transform 0.18s ease;
	}

	.chip__side :global(.chip__chev--open) {
		transform: rotate(180deg);
	}
</style>
