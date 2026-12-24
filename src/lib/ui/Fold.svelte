<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ChevronDown } from '@lucide/svelte';

	let { title, note = '', children }: { title: string; note?: string; children: Snippet } = $props();

	const id = $props.id();
	let open = $state(false);
</script>

<section class="fold ui-glass">
	<button type="button" class="fold__head" aria-expanded={open} aria-controls={open ? id : undefined} onclick={() => (open = !open)}>
		<span class="fold__title">{title}</span>
		<span class="fold__note">{note}</span>
		<span class="fold__chev" class:fold__chev--open={open}><ChevronDown size={16} /></span>
	</button>
	{#if open}<div class="fold__body" {id}>{@render children()}</div>{/if}
</section>

<style>
	.fold {
		flex-shrink: 0;
		border-radius: var(--ui-radius);
	}

	.fold__head {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 11px 14px;
		border: 0;
		border-radius: var(--ui-radius);
		background: transparent;
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;
	}

	.fold__title {
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
		white-space: nowrap;
	}

	.fold__note {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-align: right;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.fold__chev {
		display: inline-flex;
		color: var(--ui-text-muted);
		transition: transform 0.15s ease;
	}

	.fold__chev--open {
		transform: rotate(180deg);
	}

	.fold__body {
		padding: 0 14px 14px;
	}
</style>
