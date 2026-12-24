<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { Ban, Check } from '@lucide/svelte';
	import { tip } from '../tooltip';

	let {
		label,
		icon = '',
		selected = false,
		excluded = false,
		oninclude,
		onexclude
	}: {
		label: string;
		icon?: string;
		selected?: boolean;
		excluded?: boolean;
		oninclude: () => void;
		onexclude?: () => void;
	} = $props();
</script>

<div class="opt">
	<button
		type="button"
		class="opt__main"
		class:opt__main--on={selected}
		class:opt__main--off={excluded}
		aria-pressed={selected}
		onclick={oninclude}
	>
		{#if icon}<span class="opt__icon">{@html icon}</span>{/if}
		<span class="opt__label">{label}</span>
		{#if selected}<Check size={14} class="opt__mark" />{/if}
		{#if excluded}<Ban size={14} class="opt__mark" />{/if}
	</button>
	{#if onexclude}
		<button
			type="button"
			class="opt__ban"
			class:opt__ban--on={excluded}
			aria-label={t('filter.excludeName', { name: label })}
			use:tip={{ text: excluded ? t('filter.unexclude') : t('filter.exclude'), side: 'top' }}
			onclick={onexclude}
		>
			<Ban size={14} />
		</button>
	{/if}
</div>

<style>
	.opt {
		display: flex;
		align-items: center;
		gap: 2px;
	}

	.opt__main {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 8px;
		min-width: 0;
		padding: 6px 8px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
		transition:
			background-color 0.12s ease,
			color 0.12s ease;
	}

	.opt__main:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.opt__main--on,
	.opt__main--on:hover {
		background: var(--ui-accent-tint);
		color: var(--ui-text-strong);
	}

	.opt__main--off,
	.opt__main--off:hover {
		background: color-mix(in srgb, var(--ui-danger) 12%, transparent);
		color: var(--ui-danger);
	}

	.opt__main--on :global(.opt__mark) {
		color: var(--ui-accent);
	}

	.opt__main :global(.opt__mark) {
		flex-shrink: 0;
	}

	.opt__icon {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		width: 15px;
		height: 15px;
	}

	.opt__icon :global(img) {
		width: 100%;
		height: 100%;
		object-fit: contain;
		border-radius: 3px;
	}

	.opt__icon :global(svg) {
		width: 100%;
		height: 100%;
	}

	.opt__label {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.opt__ban {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-muted);
		opacity: 0;
		cursor: pointer;
		transition:
			opacity 0.12s ease,
			color 0.12s ease,
			background-color 0.12s ease;
	}

	.opt:hover .opt__ban,
	.opt__ban:focus-visible,
	.opt__ban--on {
		opacity: 1;
	}

	.opt__ban:hover,
	.opt__ban--on {
		background: var(--ui-surface-hover);
		color: var(--ui-danger);
	}
</style>
