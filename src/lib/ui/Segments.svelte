<script lang="ts" generics="T extends string">
	import type { Boxes } from '@lucide/svelte';

	type Item = { id: T; label: string; icon?: typeof Boxes };

	let { items, value, label, panel, onpick }: { items: readonly Item[]; value: T; label: string; panel?: string; onpick: (next: T) => void } = $props();

	const STEPS: Record<string, number> = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };

	function move(e: KeyboardEvent) {
		const at = items.findIndex((x) => x.id === value);
		const to = e.key === 'Home' ? 0 : e.key === 'End' ? items.length - 1 : e.key in STEPS ? (at + STEPS[e.key] + items.length) % items.length : -1;
		if (to < 0) return;
		e.preventDefault();
		onpick(items[to].id);
		(e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('[role="tab"]')[to]?.focus();
	}
</script>

<div class="segments" role="tablist" tabindex="-1" aria-label={label} onkeydown={move}>
	{#each items as x (x.id)}
		{@const Icon = x.icon}
		<button
			type="button"
			role="tab"
			class="segment"
			class:segment--active={value === x.id}
			aria-selected={value === x.id}
			aria-controls={panel}
			tabindex={value === x.id ? 0 : -1}
			onclick={() => onpick(x.id)}
		>
			{#if Icon}<Icon size={15} />{/if}
			{x.label}
		</button>
	{/each}
</div>

<style>
	.segments {
		display: inline-flex;
		flex-shrink: 0;
		gap: 4px;
		padding: 4px 6px 6px 4px;
		border-radius: var(--ui-radius);
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	.segment {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		padding: 6px 14px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		white-space: nowrap;
		cursor: pointer;
	}

	.segment:hover {
		color: var(--ui-text-strong);
	}

	.segment--active,
	.segment--active:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-weight: 700;
	}
</style>
