<script lang="ts">
	import { onMount } from 'svelte';
	import { FolderInput, ListChecks, Plus, SquarePlus } from '@lucide/svelte';
	import Menu from '#lib/ui/Menu.svelte';
	import { page } from '$app/state';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { createHomeScreen } from '#lib/packages/home/index.ts';
	import { InstancesFacade, type InstanceCategoryDto, type InstanceListRowDto } from '#lib/packages/instances/index.ts';
	import { activeAccount, listMicrosoftAccounts } from '#lib/ui/account.ts';
	import { describeVersion, displayName, errorText, isCancelled, splitVersionId } from '#lib/ui/home/describe.ts';
	import { openFolder } from '#lib/ui/folders.ts';
	import { GameLauncher, onPlayStatsChanged } from '#lib/ui/launch.svelte.ts';
	import { library } from '#lib/ui/library.svelte.ts';
	import { createDialog } from '#lib/ui/create/createDialog.svelte.ts';
	import LibraryDialogHost from '#lib/ui/library/LibraryDialogHost.svelte';
	import { LibraryDialogs } from '#lib/ui/library/LibraryDialogs.svelte.ts';
	import LibraryFilterBar from '#lib/ui/library/LibraryFilterBar.svelte';
	import LibraryGroupMenu from '#lib/ui/library/LibraryGroupMenu.svelte';
	import LibraryHeader from '#lib/ui/library/LibraryHeader.svelte';
	import LibraryList from '#lib/ui/library/LibraryList.svelte';
	import { LibraryPick } from '#lib/ui/library/LibraryPick.svelte.ts';
	import LibraryPickBar from '#lib/ui/library/LibraryPickBar.svelte';
	import RemoveManyDialog from '#lib/ui/library/RemoveManyDialog.svelte';
	import LibrarySortMenu from '#lib/ui/library/LibrarySortMenu.svelte';
	import { LibraryView } from '#lib/ui/library/LibraryView.svelte.ts';
	import type { LibraryFilter } from '#lib/ui/library/libraryFilters.ts';
	import type { LibraryRowActions } from '#lib/ui/library/libraryRowActions.ts';
	import { listLook } from '#lib/ui/listLook.svelte.ts';
	import ListLookToggle from '#lib/ui/ListLookToggle.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import UpdateNotice from '#lib/ui/UpdateNotice.svelte';
	import { navigateApp } from '#lib/navigateApp.ts';

	const instances = new InstancesFacade();
	const screen = createHomeScreen();
	const launcher = new GameLauncher(() => refresh());
	const look = listLook('instances');

	const rows = $derived(library.rows);
	const categories = $derived(library.categories);
	const primaries = $derived(rows.filter((r) => r.kind === 'primary'));

	const view = new LibraryView(
		() => library.rows,
		() => library.categories
	);
	const dialogs = new LibraryDialogs({
		categories: () => library.categories,
		primaries: () => library.rows.filter((r) => r.kind === 'primary'),
		refresh: () => refresh(),
		onCategoryCreated: (id) => view.only({ kind: 'category', value: id }),
		report: (message) => (error = message)
	});

	const pick = new LibraryPick(
		() => view.visible,
		() => refresh(),
		(message) => (error = message)
	);

	let homeNick = $state<string | null>(null);
	let ready = $state(false);
	let error = $state<string | null>(null);

	const busy = $derived(launcher.busy);

	const visible = $derived(view.visible);
	const emptyText = $derived(
		rows.length === 0
			? t('instances.empty.none')
			: view.filters.has({ kind: 'favorites' })
				? t('instances.empty.favorites')
				: view.filters.items.some((f) => f.kind === 'category')
					? t('instances.empty.category')
					: t('common.nothingFound')
	);

	function filterFromUrl(): LibraryFilter | null {
		const v = page.url.searchParams.get('filter') ?? '';
		if (v === 'favorites') return { kind: 'favorites' };
		if (v.startsWith('cat:') && v.length > 4) return { kind: 'category', value: v.slice(4) };
		return null;
	}

	async function refresh() {
		try {
			await library.refreshInstances();
			view.dropMissingCategories();
		} catch (e) {
			error = errorText(e);
		}
	}

	async function act(task: () => Promise<unknown>) {
		error = null;
		await dialogs.attempt(task);
	}

	let libraryArea = $state<HTMLDivElement>();

	function nickFor(row: InstanceListRowDto): string | null {
		return homeNick || row.nick?.trim() || null;
	}

	async function play(row: InstanceListRowDto) {
		const nick = nickFor(row);
		if (!nick) return void navigateApp('/accounts');
		await launcher.run(() => instances.launchRow(row.rowId, nick), splitVersionId(row.sourceVersionId).game, displayName(row), row.rowId);
	}

	const rowActions: LibraryRowActions = {
		open: (row) =>
			void navigateApp(`/instances/browse?row=${encodeURIComponent(row.rowId)}&label=${encodeURIComponent(displayName(row))}`),
		play: (row) => void play(row),
		toggleFavorite: (row) =>
			void act(() => (row.isFavorite ? instances.favoriteRemove(row.rowId) : instances.favoriteAdd(row.rowId))),
		openFolder: (row) => void act(() => openFolder.instance(row.rowId)),
		copy: (row) => dialogs.openCopy(row.sourceVersionId),
		shortcut: (row) => (dialogs.shortcutFor = row),
		rename: (row) => dialogs.openRename(row),
		toggleCategory: (cat: InstanceCategoryDto, row) =>
			void act(() =>
				cat.rowIds.includes(row.rowId) ? instances.categoryRemoveRow(cat.categoryId, row.rowId) : instances.categoryAddRow(cat.categoryId, row.rowId)
			),
		newCategory: (row) => dialogs.openNewCategory(row.rowId),
		remove: (row) => {
			if (row.isFavorite) error = t('err.favoriteIsKept');
			else if (row.locked) error = t('instance.lock.deleteLocked');
			else dialogs.removeRow = row;
		}
	};

	onMount(() => {
		const fromUrl = filterFromUrl();
		if (fromUrl) view.only(fromUrl);
		let stop: (() => void) | undefined;
		void (async () => {
			try {
				const persist = await screen.loadPersist();
				homeNick = activeAccount(persist, await listMicrosoftAccounts())?.name ?? null;
			} catch {
				homeNick = null;
			}
			await refresh();
			ready = true;
			stop = await onPlayStatsChanged(() => void refresh());
		})();
		return () => stop?.();
	});
</script>

<div class="page" bind:this={libraryArea}>
	<Menu contextOnly contextTarget={libraryArea} label={t('nav.instances')}>
		{#snippet children(close)}
			<button type="button" class="menu-item" onclick={() => { close(); createDialog.show(); }}>
				<Plus size={17} /> {t('instances.new')}
			</button>
			<button type="button" class="menu-item" onclick={() => { close(); dialogs.openNewCategory(null); }}>
				<SquarePlus size={16} /> {t('content.group.new')}
			</button>
		{/snippet}
	</Menu>
	<LibraryHeader bind:query={view.query} />

	<div class="toolbar">
		<LibraryFilterBar
			{view}
			{categories}
			onnewcategory={() => dialogs.openNewCategory(null)}
			oneditcategory={(cat) => dialogs.openEditCategory(cat)}
			ondeletecategory={(cat) => (dialogs.removeCategory = cat)}
		/>
		<div class="toolbar__right">
			<LibrarySortMenu prefs={view.prefs} />
			<LibraryGroupMenu prefs={view.prefs} />
			<ListLookToggle {look} grouping={false} />
			{#if rows.length > 1 && !pick.on}
				<button type="button" class="ui-btn" onclick={() => pick.start()}><ListChecks size={16} /> {t('library.pick.start')}</button>
			{/if}
		</div>
	</div>

	{#if pick.on}<LibraryPickBar {pick} />{/if}

	<UpdateNotice {launcher} />

	{#if error}
		<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>
	{/if}

	<div class="scroll">
		{#if !ready}
			<ul class="ghosts" aria-busy="true">
				{#each [0, 1, 2] as i (i)}
					<li class="ghost"></li>
				{/each}
			</ul>
		{:else if visible.length === 0}
			<p class="empty">{emptyText}</p>
			{#if rows.length === 0}
				<div class="empty-import">
					<button type="button" class="ui-btn" onclick={() => createDialog.openImport()}>
						<FolderInput size={16} /> {t('import.open')}
					</button>
				</div>
			{/if}
		{:else}
			<LibraryList
				groups={view.groups}
				{categories}
				categoriesOfRow={(row) => view.categoriesOfRow(row)}
				{busy}
				tile={look.view === 'tiles'}
				{pick}
				actions={rowActions}
			/>
		{/if}
	</div>
</div>

{#if pick.removal}<RemoveManyDialog {pick} />{/if}

<LibraryDialogHost {dialogs} {primaries} {homeNick} />

<style>
	.page {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		flex: 1;
	}

	.toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px 12px;
	}

	.page > :global(.ui-error) {
		white-space: pre-line;
	}

	.toolbar__right {
		display: flex;
		align-items: center;
		gap: 8px;
		margin-left: auto;
	}

	.scroll {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
	}

	.ghosts {
		display: flex;
		flex-direction: column;
		gap: 2px;
		margin: 0;
		padding: 4px;
		list-style: none;
	}

	.ghost {
		min-height: 60px;
		border-radius: 9px;
		background: var(--ui-surface);
		opacity: 0.6;
	}

	.empty {
		margin: 24px 0;
		color: var(--ui-text-muted);
		font-size: 13px;
		text-align: center;
	}

	.empty-import {
		display: flex;
		justify-content: center;
	}
</style>
