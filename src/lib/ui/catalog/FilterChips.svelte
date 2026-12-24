<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { Ban, CircleX, X } from '@lucide/svelte';

	export type FilterChip = { key: string; label: string; excluded?: boolean; onremove: () => void };

	let { chips, onclear }: { chips: FilterChip[]; onclear: () => void } = $props();
</script>

{#if chips.length > 0}
	<div class="chips">
		{#if chips.length >= 2}
			<button type="button" class="chip" onclick={onclear}>
				<CircleX size={15} />
				{t('filter.clearAll')}
			</button>
		{/if}
		{#each chips as c (c.key)}
			<button type="button" class="chip" class:chip--excluded={c.excluded} onclick={c.onremove}>
				{#if c.excluded}<Ban size={14} />{:else}<X size={14} />{/if}
				{c.label}
			</button>
		{/each}
	</div>
{/if}

<style>
	.chips {
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		gap: 6px;
	}

	.chip {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 28px;
		padding: 0 10px;
		border: 0;
		border-radius: 9px;
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		font-weight: 600;
		line-height: 1;
		cursor: pointer;
		transition:
			color 0.15s ease,
			background-color 0.15s ease,
			transform 0.15s ease;
	}

	.chip:hover {
		color: var(--ui-text-strong);
	}

	.chip:active {
		transform: scale(0.95);
	}

	.chip--excluded {
		background: color-mix(in srgb, var(--ui-danger) 16%, var(--ui-chip));
		color: var(--ui-danger);
	}

	.chip--excluded:hover {
		background: color-mix(in srgb, var(--ui-danger) 26%, var(--ui-chip));
		color: var(--ui-danger);
	}
</style>
