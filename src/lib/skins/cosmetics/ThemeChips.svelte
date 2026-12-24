<script lang="ts">
	import { tick } from 'svelte';
	import { LayoutGrid } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PinnedTabs from '../PinnedTabs.svelte';
	import { themeName, type Theme } from './catalog';
	import { lookOf } from './themeLook';

	let { themes, active, label, onpick }: { themes: { theme: Theme; count: number }[]; active: string | null; label: string; onpick: (id: string | null) => void } = $props();

	const ALL = 'all';

	let chips = $state<HTMLElement | null>(null);

	const tabs = $derived([
		{ id: ALL, name: t('cosmetics.slot.all'), tint: '#94a3b8' },
		...themes.map(({ theme, count }) => ({ id: theme.id, name: themeName(theme), hint: `${themeName(theme)} · ${count}`, tint: lookOf(theme.id).tint }))
	]);

	function jump(id: string, top: number) {
		onpick(id === ALL ? null : id);
		void tick().then(() => chips?.closest<HTMLElement>('.lists')?.scrollTo({ top }));
	}
</script>

<div class="themes" bind:this={chips} role="group" aria-label={label}>
	<button type="button" class="theme" class:theme--active={!active} aria-pressed={!active} onclick={() => onpick(null)}>{t('cosmetics.slot.all')}</button>
	{#each themes as { theme, count } (theme.id)}
		{@const { icon: Icon, tint } = lookOf(theme.id)}
		<button type="button" class="theme" class:theme--active={active === theme.id} style:--tint={tint} aria-pressed={active === theme.id} onclick={() => onpick(active === theme.id ? null : theme.id)}>
			<span class="theme__icon" aria-hidden="true"><Icon size={14} strokeWidth={2.4} /></span>
			{themeName(theme)}
			<span class="theme__count">{count}</span>
		</button>
	{/each}
</div>

<PinnedTabs {tabs} active={active ?? ALL} {label} gap={18} row={1} onpick={jump}>
	{#snippet picture(id)}
		{@const Icon = id === ALL ? LayoutGrid : lookOf(id).icon}
		<Icon size={15} strokeWidth={2.4} />
	{/snippet}
</PinnedTabs>

<style>
	.themes {
		display: flex;
		flex-wrap: wrap;
		gap: 7px;
	}

	.theme {
		--tint: #94a3b8;
		display: inline-flex;
		align-items: center;
		gap: 7px;
		min-height: 32px;
		padding: 4px 11px;
		border: 0;
		border-radius: var(--ui-radius-lg);
		background: linear-gradient(180deg, color-mix(in srgb, var(--tint) 24%, var(--ui-surface)), color-mix(in srgb, var(--tint) 10%, var(--ui-surface)));
		box-shadow: var(--ui-glass);
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease,
			transform 0.2s cubic-bezier(0.2, 0.8, 0.2, 1);
	}

	.theme:hover {
		background: linear-gradient(180deg, color-mix(in srgb, var(--tint) 38%, var(--ui-surface)), color-mix(in srgb, var(--tint) 20%, var(--ui-surface)));
		color: var(--ui-text-strong);
		transform: translateY(-1px);
	}

	.theme--active,
	.theme--active:hover {
		background: linear-gradient(180deg, color-mix(in srgb, var(--tint) 60%, var(--ui-surface)), color-mix(in srgb, var(--tint) 42%, var(--ui-surface)));
		color: var(--ui-text-strong);
		font-weight: 600;
	}

	.theme:focus-visible {
		outline: 2px solid var(--ui-accent);
		outline-offset: 2px;
	}

	.theme__icon {
		display: inline-flex;
		color: color-mix(in srgb, var(--tint) 78%, var(--ui-text-strong));
	}

	.theme--active .theme__icon {
		color: inherit;
	}

	.theme__count {
		min-width: 18px;
		padding: 1px 5px;
		border-radius: 999px;
		background: color-mix(in srgb, var(--tint) 22%, transparent);
		font-size: 11px;
		text-align: center;
	}
</style>
