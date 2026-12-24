<script lang="ts">
	import { Layers, LayoutGrid, List } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { ListLook } from '#lib/ui/listLook.svelte.ts';

	let { look, grouping = true }: { look: ListLook; grouping?: boolean } = $props();

	const VIEWS = [
		{ id: 'rows', icon: List, label: 'home.view.rows' },
		{ id: 'tiles', icon: LayoutGrid, label: 'home.view.tiles' }
	] as const;
</script>

<span class="look">
	<span class="look__pair" role="radiogroup" aria-label={t('home.view')}>
		{#each VIEWS as v (v.id)}
			<button
				type="button"
				class="look__btn"
				class:look__btn--on={look.view === v.id}
				role="radio"
				aria-checked={look.view === v.id}
				aria-label={t(v.label)}
				use:tip={{ text: t(v.label), side: 'top' }}
				onclick={() => look.setView(v.id)}
			>
				<v.icon size={15} />
			</button>
		{/each}
	</span>
	{#if grouping}
		<span class="look__pair">
			<button
				type="button"
				class="look__btn"
				class:look__btn--on={look.grouped}
				aria-pressed={look.grouped}
				aria-label={t('home.view.byVersion')}
				use:tip={{ text: t('home.view.byVersion'), side: 'top' }}
				onclick={() => look.setGrouped(!look.grouped)}
			>
				<Layers size={15} />
			</button>
		</span>
	{/if}
</span>

<style>
	.look {
		display: inline-flex;
		flex-direction: row;
		align-items: center;
		gap: 6px;
	}

	.look__pair {
		display: inline-flex;
		flex-direction: row;
		gap: 2px;
		padding: 3px;
		border-radius: 10px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.look__btn {
		display: grid;
		place-items: center;
		width: 28px;
		height: 26px;
		padding: 0;
		border: 0;
		border-radius: 7px;
		background: transparent;
		color: var(--ui-text-muted);
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease;
	}

	.look__btn:hover {
		color: var(--ui-text-strong);
	}

	.look__btn--on,
	.look__btn--on:hover {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}
</style>
