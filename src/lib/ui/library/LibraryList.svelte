<script lang="ts">
	import type { InstanceCategoryDto, InstanceListRowDto } from '#lib/packages/instances/index.ts';
	import { ChevronDown } from '@lucide/svelte';
	import LibraryRow from './LibraryRow.svelte';
	import { libraryFold } from './libraryFold.svelte.ts';
	import type { LibraryPick } from './LibraryPick.svelte.ts';
	import type { LibraryRowActions } from './libraryRowActions.ts';
	import type { RowGroup } from './libraryTypes.ts';

	let {
		groups,
		categories,
		categoriesOfRow,
		busy,
		tile,
		pick,
		actions
	}: {
		groups: readonly RowGroup<InstanceListRowDto>[];
		categories: readonly InstanceCategoryDto[];
		categoriesOfRow: (row: InstanceListRowDto) => InstanceCategoryDto[];
		busy: boolean;
		tile: boolean;
		pick: LibraryPick;
		actions: LibraryRowActions;
	} = $props();
</script>

{#each groups as group (group.key)}
	{@const folded = !!group.label && libraryFold.isFolded(group.key)}
	<section class="group">
		{#if group.label}
			<h3 class="group__title">
				<button type="button" class="group__fold" aria-expanded={!folded} onclick={() => libraryFold.toggle(group.key, group.label ?? '')}>
					<span class="group__chev" class:group__chev--closed={folded} aria-hidden="true"><ChevronDown size={15} /></span>
					{#if group.emoji}<span aria-hidden="true">{group.emoji}</span>{/if}
					{group.label}
					<span class="group__count">{group.rows.length}</span>
				</button>
			</h3>
		{/if}
		{#if !folded}
			<ul class="list" class:list--tiles={tile}>
				{#each group.rows as row (row.rowId)}
					<LibraryRow {row} rowCategories={categoriesOfRow(row)} {categories} {busy} {tile} {pick} {actions} />
				{/each}
			</ul>
		{/if}
	</section>
{/each}

<style>
	.group + .group {
		margin-top: 14px;
	}

	.group__title {
		display: flex;
		align-items: center;
		gap: 6px;
		margin: 0 0 8px 0;
		color: var(--ui-text-muted);
		font-size: 13px;
		font-weight: 700;
		letter-spacing: 0.02em;
	}

	.group__fold {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 3px 8px 3px 4px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: inherit;
		font: inherit;
		letter-spacing: inherit;
		cursor: pointer;
		transition: background-color 0.12s ease, color 0.12s ease;
	}

	.group__fold:hover {
		color: var(--ui-text-strong);
	}

	.group__chev {
		display: inline-flex;
		transition: transform 0.15s ease;
	}

	.group__chev--closed {
		transform: rotate(-90deg);
	}

	.group__count {
		padding: 1px 7px;
		border-radius: 7px;
		background: var(--ui-field);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.list {
		display: flex;
		flex-direction: column;
		gap: 2px;
		margin: 0;
		padding: 4px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		list-style: none;
	}

	.list.list--tiles {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
		gap: 8px;
		padding: 0;
		background: none;
		box-shadow: none;
	}
</style>
