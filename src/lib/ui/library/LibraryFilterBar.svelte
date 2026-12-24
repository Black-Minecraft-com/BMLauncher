<script lang="ts">
	import { Check, Filter, Pencil, Plus, Star, Trash2, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { InstanceCategoryDto } from '#lib/packages/instances/index.ts';
	import Menu from '#lib/ui/Menu.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { LibraryFilter } from './libraryFilters.ts';
	import type { FilterOption, LibraryView } from './LibraryView.svelte.ts';

	let {
		view,
		categories,
		onnewcategory,
		oneditcategory,
		ondeletecategory
	}: {
		view: LibraryView;
		categories: readonly InstanceCategoryDto[];
		onnewcategory: () => void;
		oneditcategory: (cat: InstanceCategoryDto) => void;
		ondeletecategory: (cat: InstanceCategoryDto) => void;
	} = $props();

	const favorites = $derived(view.favoriteCount);
	const manyLoaders = $derived(view.loaderOptions.length > 1 || view.loaderOptions.some((o) => o.picked));
	const manyGames = $derived(view.gameOptions.length > 1 || view.gameOptions.some((o) => o.picked));

	function chipLabel(f: LibraryFilter): string {
		if (f.kind === 'favorites') return t('instances.favorites');
		if (f.kind === 'category') return categories.find((c) => c.categoryId === f.value)?.label ?? f.value;
		return f.value;
	}

	function chipCategory(f: LibraryFilter): InstanceCategoryDto | null {
		return f.kind === 'category' ? (categories.find((c) => c.categoryId === f.value) ?? null) : null;
	}
</script>

{#snippet option(o: FilterOption, label: string, toggle: () => void, emoji?: string | null)}
	<button type="button" class="menu-item" onclick={toggle}>
		<span class="pick">{#if o.picked}<Check size={15} />{/if}</span>
		{#if emoji}<span aria-hidden="true">{emoji}</span>{/if}
		{label}
		<span class="count">{o.count}</span>
	</button>
{/snippet}

<div class="bar">
	<Menu label={t('library.filter.add')} text={t('library.filter.add')} icon={Filter} align="left">
		{#snippet children(close)}
			{#if favorites > 0 || view.filters.has({ kind: 'favorites' })}
				<button type="button" class="menu-item" onclick={() => (view.toggle({ kind: 'favorites' }), close())}>
					<span class="pick">{#if view.filters.has({ kind: 'favorites' })}<Check size={15} />{:else}<Star size={15} />{/if}</span>
					{t('instances.favorites')}
					<span class="count">{favorites}</span>
				</button>
				<div class="menu-sep"></div>
			{/if}
			{#if manyLoaders}
				<div class="menu-caption">{t('library.filter.loader')}</div>
				{#each view.loaderOptions as o (o.value)}
					{@render option(o, o.value, () => view.toggle({ kind: 'loader', value: o.value }))}
				{/each}
				<div class="menu-sep"></div>
			{/if}
			{#if manyGames}
				<div class="menu-caption">{t('library.filter.game')}</div>
				{#each view.gameOptions as o (o.value)}
					{@render option(o, o.value, () => view.toggle({ kind: 'game', value: o.value }))}
				{/each}
				<div class="menu-sep"></div>
			{/if}
			{#if view.categoryOptions.length}
				<div class="menu-caption">{t('instances.categories')}</div>
				{#each view.categoryOptions as o (o.value)}
					{@const cat = categories.find((c) => c.categoryId === o.value)}
					{@render option(o, cat?.label ?? o.value, () => view.toggle({ kind: 'category', value: o.value }), cat?.emoji)}
				{/each}
			{/if}
			{#if view.emptyCategories.length}
				<div class="menu-caption">{t('library.filter.emptyCategories')}</div>
				{#each view.emptyCategories as cat (cat.categoryId)}
					<div class="hollow">
						<span class="hollow__name">{cat.emoji ?? ''} {cat.label}</span>
						<button type="button" class="chip__btn" aria-label={t('instances.editCategory')} use:tip={{ text: t('instances.editCategoryTip'), side: 'top' }} onclick={() => (close(), oneditcategory(cat))}>
							<Pencil size={12} />
						</button>
						<button type="button" class="chip__btn chip__btn--danger" aria-label={t('instances.deleteCategory', { name: cat.label })} use:tip={{ text: t('instances.deleteCategoryTip'), side: 'top' }} onclick={() => (close(), ondeletecategory(cat))}>
							<Trash2 size={13} />
						</button>
					</div>
				{/each}
			{/if}
			<button type="button" class="menu-item" onclick={() => (close(), onnewcategory())}>
				<span class="pick"><Plus size={15} /></span>
				{t('instances.newCategory')}
			</button>
		{/snippet}
	</Menu>

	{#each view.filters.items as filter (filter.kind + ':' + ('value' in filter ? filter.value : ''))}
		{@const cat = chipCategory(filter)}
		<span class="chip">
			{#if cat?.emoji}<span aria-hidden="true">{cat.emoji}</span>{/if}
			{chipLabel(filter)}
			{#if cat}
				<button
					type="button"
					class="chip__btn"
					aria-label={t('instances.editCategory')}
					use:tip={{ text: t('instances.editCategoryTip'), side: 'top' }}
					onclick={() => oneditcategory(cat)}
				>
					<Pencil size={12} />
				</button>
				<button
					type="button"
					class="chip__btn chip__btn--danger"
					aria-label={t('instances.deleteCategory', { name: cat.label })}
					use:tip={{ text: t('instances.deleteCategoryTip'), side: 'top' }}
					onclick={() => ondeletecategory(cat)}
				>
					<Trash2 size={13} />
				</button>
			{/if}
			<button type="button" class="chip__btn" aria-label={t('library.filter.remove')} onclick={() => view.remove(filter)}>
				<X size={13} />
			</button>
		</span>
	{/each}

	{#if !view.filters.empty}
		<button type="button" class="clear" onclick={() => view.clearFilters()}>{t('library.filter.clear')}</button>
	{/if}
</div>

<style>
	.bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.pick {
		display: inline-flex;
		width: 15px;
		color: var(--ui-text-strong);
	}

	.count {
		margin-left: auto;
		padding-left: 14px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.hollow {
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 4px 10px;
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.hollow__name {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.chip {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 4px 6px 4px 10px;
		border-radius: 999px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-strong);
		font-size: 12px;
	}

	.chip__btn {
		display: flex;
		padding: 2px;
		border: 0;
		border-radius: 50%;
		background: transparent;
		color: var(--ui-text-muted);
		cursor: pointer;
	}

	.chip__btn:hover {
		color: var(--ui-text-strong);
	}

	.chip__btn--danger:hover {
		color: var(--ui-danger);
	}

	.clear {
		padding: 4px 8px;
		border: 0;
		background: transparent;
		color: var(--ui-text-muted);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.clear:hover {
		color: var(--ui-text-strong);
	}
</style>
