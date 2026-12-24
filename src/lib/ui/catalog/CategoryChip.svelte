<script lang="ts">
	import { categoryInfo, categoryName } from './labels';

	let { id, onpick }: { id: string; onpick?: () => void } = $props();

	const info = $derived(categoryInfo(id));
</script>

{#if info}
	{#if onpick}
		<button type="button" class="chip chip--btn" onclick={onpick}>
			{#if info.icon}<span class="chip__icon" aria-hidden="true">{@html info.icon}</span>{/if}
			{categoryName(id)}
		</button>
	{:else}
		<span class="chip">
			{#if info.icon}<span class="chip__icon" aria-hidden="true">{@html info.icon}</span>{/if}
			{categoryName(id)}
		</span>
	{/if}
{/if}

<style>
	.chip {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding: 2px 8px;
		border: 0;
		border-radius: 999px;
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 11px;
		white-space: nowrap;
	}

	.chip--btn {
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease;
	}

	.chip--btn:hover {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}

	.chip__icon {
		display: inline-flex;
		width: 12px;
		height: 12px;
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
</style>
