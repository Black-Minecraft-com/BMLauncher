<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ChevronDown } from '@lucide/svelte';
	import { isSectionOpen, toggleSection } from './filterMemory.svelte';

	let {
		id,
		title,
		count = 0,
		plain = false,
		children
	}: { id: string; title: string; count?: number; plain?: boolean; children: Snippet } = $props();

	const open = $derived(isSectionOpen(id));
</script>

<section class="section" class:section--card={!plain} class:ui-glass={!plain}>
	<button type="button" class="section__head" aria-expanded={open} onclick={() => toggleSection(id)}>
		<h3 class="section__title">{title}</h3>
		{#if count > 0}<span class="section__count">{count}</span>{/if}
		<ChevronDown size={16} class={open ? 'section__chev section__chev--open' : 'section__chev'} />
	</button>
	{#if open}
		<div class="section__body">{@render children()}</div>
	{/if}
</section>

<style>
	.section {
		flex-shrink: 0;
	}

	.section--card {
		border-radius: var(--ui-radius);
	}

	.section__head {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		padding: 0;
		border: 0;
		background: transparent;
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;
	}

	.section--card > .section__head {
		padding: 12px 14px;
	}

	.section__title {
		flex: 1;
		min-width: 0;
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 700;
	}

	.section__count {
		min-width: 18px;
		padding: 1px 6px;
		border-radius: 999px;
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
		font-size: 11px;
		font-weight: 700;
		text-align: center;
	}

	.section__head :global(.section__chev) {
		flex-shrink: 0;
		color: var(--ui-text-muted);
		transition:
			transform 0.18s ease,
			color 0.12s ease;
	}

	.section__head:hover :global(.section__chev) {
		color: var(--ui-text-strong);
	}

	.section__head :global(.section__chev--open) {
		transform: rotate(180deg);
	}

	.section__body {
		padding-top: 8px;
	}

	.section--card > .section__body {
		padding: 0 14px 14px;
	}
</style>
