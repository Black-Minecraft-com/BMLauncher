<script lang="ts">
	import type { Snippet } from 'svelte';
	import { fly } from 'svelte/transition';
	import { ChevronDown } from '@lucide/svelte';

	let { title, open = $bindable(), plain = false, children }: { title: string; open: boolean; plain?: boolean; children: Snippet } = $props();
</script>

<section class="group">
	<button type="button" class="group__head" aria-expanded={open} onclick={() => (open = !open)}>
		<ChevronDown size={18} class={open ? 'chev' : 'chev chev--closed'} />
		{title}
	</button>
	{#if open}
		<div class={plain ? 'stack' : 'grid'} transition:fly={{ y: -6, duration: 160 }}>
			{@render children()}
		</div>
	{/if}
</section>

<style>
	.group {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.group__head {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		align-self: flex-start;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--ui-text-strong);
		font: inherit;
		font-size: 18px;
		font-weight: 700;
		cursor: pointer;
	}

	.group__head :global(.chev) {
		color: var(--ui-text-muted);
		transition: transform 0.18s ease;
	}

	.group__head :global(.chev--closed) {
		transform: rotate(-90deg);
	}

	.stack {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
		gap: 12px;
	}

	@media (max-width: 1100px) {
		.grid {
			grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
			gap: 10px;
		}
	}
</style>
