<script lang="ts">
	import { Check, Copy, FolderOpen, Files, Lock, MonitorUp, Pencil, Plus, SlidersHorizontal, Tag, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { InstanceCategoryDto, InstanceListRowDto } from '#lib/packages/instances/index.ts';
	import { displayName } from '#lib/ui/home/describe.ts';
	import Menu from '#lib/ui/Menu.svelte';
	import { openInstanceSettings } from '#lib/ui/instance/instanceSettingsState.svelte.ts';
	import type { LibraryRowActions } from './libraryRowActions.ts';

	let {
		anchor,
		row,
		categories,
		actions
	}: { anchor?: HTMLElement; row: InstanceListRowDto; categories: readonly InstanceCategoryDto[]; actions: LibraryRowActions } = $props();
</script>

<Menu contextTarget={anchor} label={t('instances.actions', { name: displayName(row) })}>
	{#snippet children(close)}
		<button type="button" class="menu-item" onclick={() => (close(), actions.openFolder(row))}>
			<FolderOpen size={15} /> {t('common.openFolder')}
		</button>
		<button type="button" class="menu-item" onclick={() => (close(), actions.open(row))}>
			<Files size={15} /> {t('instances.open')}
		</button>
		<button type="button" class="menu-item" onclick={() => (close(), openInstanceSettings(row.rowId))}>
			<SlidersHorizontal size={15} /> {t('instance.tab.settings')}
		</button>
		<button type="button" class="menu-item" onclick={() => (close(), actions.copy(row))}>
			<Copy size={15} /> {t('instances.makeCopy')}
		</button>
		<button type="button" class="menu-item" onclick={() => (close(), actions.shortcut(row))}>
			<MonitorUp size={15} /> {t('shortcut.menu')}
		</button>
		<button type="button" class="menu-item" disabled={row.locked} onclick={() => (close(), actions.rename(row))}>
			<Pencil size={15} /> {t('common.rename')}
		</button>
		<div class="menu-sep"></div>
		<div class="menu-caption">{t('instances.categories')}</div>
		{#each categories as cat (cat.categoryId)}
			<button type="button" class="menu-item" onclick={() => actions.toggleCategory(cat, row)}>
				{#if cat.rowIds.includes(row.rowId)}<Check size={15} />{:else}<Tag size={15} />{/if}
				{#if cat.emoji}<span aria-hidden="true">{cat.emoji}</span>{/if}
				{cat.label}
			</button>
		{/each}
		<button type="button" class="menu-item" onclick={() => (close(), actions.newCategory(row))}>
			<Plus size={15} /> {t('instances.newCategory')}
		</button>
		{#if row.deletable}
			<div class="menu-sep"></div>
			<button type="button" class="menu-item" class:menu-item--danger={!row.isFavorite && !row.locked} disabled={row.locked} onclick={() => (close(), actions.remove(row))}>
				{#if row.isFavorite || row.locked}<Lock size={15} />{:else}<Trash2 size={15} />{/if}
				{row.locked ? t('instance.lock.on') : t('common.delete')}
			</button>
		{/if}
	{/snippet}
</Menu>
