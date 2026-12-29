<script lang="ts">
	import LockSticker from '#lib/ui/instance/LockSticker.svelte';
	import { iconFor } from '#lib/ui/library/spareIcon.svelte.ts';
	import { untrack } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { APP_NAME } from '#lib/ui/nav.ts';
	import { page } from '$app/state';
	import { navigateApp } from '#lib/navigateApp.ts';
	import { InstancesFacade } from '#lib/packages/instances/index.ts';
	import { library } from '#lib/ui/library.svelte.ts';
	import { BUILD_NAME_MAX, CATEGORY_NAME_MAX } from '#lib/packages/instances/domain/emoji.ts';
	import { GameLauncher } from '#lib/ui/launch.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import UpdateNotice from '#lib/ui/UpdateNotice.svelte';
	import ShaderHelp from '#lib/ui/ShaderHelp.svelte';
	import { trouble } from '#lib/ui/trouble/trouble.svelte.ts';
	import TroubleMark from '#lib/ui/trouble/TroubleMark.svelte';
	import InstanceFiles from '#lib/ui/instance/InstanceFiles.svelte';
	import SourceSwitch from '#lib/ui/catalog/SourceSwitch.svelte';
	import { catalogSource, setCatalogSource } from '#lib/ui/catalog/catalogSource.svelte.ts';
	import InstanceContent from '#lib/ui/instance/InstanceContent.svelte';
	import type { ContentKind } from '#lib/ui/instance/contentUpdates.svelte.ts';
	import { watchInstanceContent } from '#lib/ui/instance/packWatch.ts';
	import InstanceShots from '#lib/ui/instance/InstanceShots.svelte';
	import InstanceWorldsTab from '#lib/ui/instance/InstanceWorldsTab.svelte';
	import { openInstanceSettings } from '#lib/ui/instance/instanceSettingsState.svelte.ts';
	import InstanceLogs from '#lib/ui/instance/InstanceLogs.svelte';
	import { contentUpdates } from '#lib/ui/instance/contentUpdates.svelte.ts';
	import { trayPlayRequest } from '#lib/ui/tray.svelte.ts';
	import { WORLD_CALL, worldHosting } from '#lib/ui/worldcall/worldCall.svelte.ts';
	import PackExportDialog from '#lib/ui/export/PackExportDialog.svelte';
	import { openFolder } from '#lib/ui/folders.ts';
	import { describeVersion, displayName, errorText, formatLastPlayed, formatPlayTime, splitVersionId } from '#lib/ui/home/describe.ts';
	import TransferDialog from '#lib/ui/instance/TransferDialog.svelte';
	import Menu from '#lib/ui/Menu.svelte';
	import Modal from '#lib/ui/Modal.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import ShortcutDialog from '#lib/ui/shortcut/ShortcutDialog.svelte';
	import { focusOnMount } from '#lib/ui/focus.ts';
	import type { InstanceCategoryDto } from '#lib/packages/instances/index.ts';
	import { ArrowLeft, ArrowLeftRight, Boxes, Check, DatabaseBackup, Files, Folder, FolderOpen, Globe, Image, Lock, LockOpen, MonitorUp, Package, Palette, Play, Plus, RefreshCw, ScrollText, Share2, SlidersHorizontal, Sparkles, Star, Tag, Users } from '@lucide/svelte';

	type Tab = 'content' | 'files' | 'worlds' | 'shots' | 'logs';

	const LEGACY: Record<string, { tab: Tab; kind?: ContentKind; section?: 'backups' }> = {
		mods: { tab: 'content', kind: 'mod' },
		resourcepacks: { tab: 'content', kind: 'resourcepack' },
		shaders: { tab: 'content', kind: 'shader' },
		datapacks: { tab: 'content', kind: 'datapack' },
		updates: { tab: 'content' },
		backups: { tab: 'worlds', section: 'backups' }
	};

	const instances = new InstancesFacade();
	const launcher = new GameLauncher(() => library.refresh());

	const rowId = $derived(page.url.searchParams.get('row')?.trim() ?? '');
	const row = $derived(library.rows.find((r) => r.rowId === rowId) ?? null);
	const label = $derived(row ? displayName(row) : page.url.searchParams.get('label')?.trim() || rowId);
	const modded = $derived(!!row && !!splitVersionId(row.sourceVersionId).loader);
	const busy = $derived(launcher.busy);
	const tabs = $derived<{ id: Tab; label: string; icon: typeof Package }[]>([
		{ id: 'content', label: t('instance.tab.content'), icon: Package },
		{ id: 'files', label: t('instance.tab.files'), icon: Files },
		{ id: 'worlds', label: t('instance.tab.worlds'), icon: Globe },
		{ id: 'shots', label: t('instance.tab.shots'), icon: Image },
		{ id: 'logs', label: t('instance.tab.logs'), icon: ScrollText }
	]);

	const updates = $derived(rowId ? contentUpdates(rowId) : null);
	const updateCount = $derived(updates?.updates.length ?? 0);

	$effect(() => {
		void updates?.check();
	});

	$effect(() => {
		watchInstanceContent(rowId || null);
		return () => watchInstanceContent(null);
	});

	let fixes = $state(0);
	let catalogKind = $state<ContentKind | null>(null);
	let contentFolder = $state('mods');
	const FOLDERS: Partial<Record<Tab, string>> = { worlds: 'saves', shots: 'screenshots', logs: 'logs' };

	async function reveal() {
		const place = tab === 'content' ? contentFolder : FOLDERS[tab];
		try {
			await openFolder.instance(rowId, place ?? null);
		} catch {
			await openFolder.instance(rowId).catch((e) => launcher.fail(errorText(e)));
		}
	}

	$effect(() => {
		void `${rowId}-${tab}-${fixes}-${at}`;
		untrack(() => (catalogKind = null));
	});
	let picked = $state<Tab | null>(null);
	const at = $derived(page.url.searchParams.get('at') ?? '');
	const spot = $derived.by(() => {
		const file = page.url.searchParams.get('file');
		return file ? { file, name: page.url.searchParams.get('name') || file } : null;
	});
	$effect(() => {
		void at;
		untrack(() => (picked = null));
	});
	let sharing = $state(false);
	let transferOpen = $state(false);
	let shortcutOpen = $state(false);
	let categoryDialog = $state<{ label: string; error: string | null } | null>(null);

	const rowCategories = $derived(row ? library.categories.filter((c) => c.rowIds.includes(row.rowId)) : []);
	const categoryText = $derived(
		rowCategories.length === 0 ? t('instance.category.none') : rowCategories.map((c) => c.label).join(', ')
	);
	const requested = $derived.by(() => {
		const raw = page.url.searchParams.get('tab') ?? '';
		return LEGACY[raw] ?? { tab: (tabs.some((x) => x.id === raw) ? raw : 'content') as Tab };
	});
	const tab = $derived<Tab>(picked && tabs.some((x) => x.id === picked) ? picked : requested.tab);

	async function play() {
		if (!row) return;
		const nick = library.account?.name || row.nick?.trim() || null;
		if (!nick) return void navigateApp('/accounts');
		await launcher.run(() => instances.launchRow(row.rowId, nick), splitVersionId(row.sourceVersionId).game, displayName(row), row.rowId);
	}

	let naming = $state(false);
	let nameDraft = $state('');
	let nameError = $state<string | null>(null);
	let nameCancelled = false;

	function startName() {
		if (!row || row.locked) return;
		nameError = null;
		nameCancelled = false;
		nameDraft = displayName(row);
		naming = true;
	}

	function cancelName() {
		nameCancelled = true;
		naming = false;
	}

	async function saveName() {
		if (!naming || nameCancelled || !row) return;
		naming = false;
		const name = nameDraft.trim();
		if (!name || name === displayName(row)) return;
		try {
			await instances.rename(row.rowId, name);
			await library.refresh();
		} catch (e) {
			nameError = errorText(e);
		}
	}

	let locking = $state(false);
	const lockTip = $derived(row?.locked ? t('instance.lock.unlockTip') : t('instance.lock.lockTip'));

	async function toggleLock() {
		if (!row || locking) return;
		locking = true;
		try {
			await instances.setLocked(row.rowId, !row.locked);
			await library.refresh();
		} finally {
			locking = false;
		}
	}

	async function toggleFavorite() {
		if (!row) return;
		await (row.isFavorite ? instances.favoriteRemove(row.rowId) : instances.favoriteAdd(row.rowId));
		await library.refresh();
	}

	async function toggleCategory(cat: InstanceCategoryDto) {
		if (!row) return;
		await (cat.rowIds.includes(row.rowId)
			? instances.categoryRemoveRow(cat.categoryId, row.rowId)
			: instances.categoryAddRow(cat.categoryId, row.rowId));
		await library.refresh();
	}

	async function confirmCategory() {
		const d = categoryDialog;
		if (!d || !row) return;
		const name = d.label.trim();
		if (!name) return void (d.error = t('instances.error.noCategoryName'));
		if (library.categories.some((c) => c.label.toLowerCase() === name.toLowerCase())) {
			return void (d.error = t('instances.error.categoryExists'));
		}
		try {
			const created = await instances.categoryCreate(name);
			await instances.categoryAddRow(created.categoryId, row.rowId);
			categoryDialog = null;
			await library.refresh();
		} catch (e) {
			d.error = errorText(e);
		}
	}

	$effect(() => {
		if (!row || busy || trayPlayRequest.rowId !== row.rowId) return;
		trayPlayRequest.rowId = null;
		void play();
	});

	function exit() {
		void navigateApp('/instances');
	}
</script>

<svelte:head>
	<title>{label} — {APP_NAME}</title>
</svelte:head>

<div class="page">
	{#if !rowId}
		<p class="empty">{t('browse.noInstance')}</p>
		<button type="button" class="ui-btn" onclick={exit}>{t('browse.toList')}</button>
	{:else}
		<header class="head">
			<button type="button" class="ui-icon-btn" aria-label={t('browse.backTip')} use:tip={{ text: t('browse.backTip'), side: 'bottom' }} onclick={exit}>
				<ArrowLeft size={17} />
			</button>
			<LockSticker locked={!!row?.locked} size={20}>
				{#if iconFor(row)}
					<img class="head__icon" src={iconFor(row)} alt="" width="48" height="48" />
				{:else}
					<span class="head__icon head__icon--empty"><Boxes size={22} strokeWidth={1.7} /></span>
				{/if}
			</LockSticker>
			<div class="head__text">
				<div class="head__name">
					{#if naming}
						<input
							class="ui-input head__input"
							maxlength={BUILD_NAME_MAX}
							aria-label={t('instances.name')}
							bind:value={nameDraft}
							use:focusOnMount
							onblur={() => void saveName()}
							onkeydown={(e) => {
								if (e.key === 'Enter') e.currentTarget.blur();
								else if (e.key === 'Escape') {
									e.preventDefault();
									e.stopPropagation();
									cancelName();
								}
							}}
						/>
					{:else if row && !row.locked}
						<h1 class="head__title head__title--rename">
							<button type="button" class="head__rename" use:tip={{ text: t('instance.renameTip'), side: 'bottom' }} onclick={startName}>{label}</button>
						</h1>
					{:else}
						<h1 class="head__title">{label}</h1>
					{/if}
					{#if tab === 'content' && catalogKind}
						<SourceSwitch value={catalogSource.value} onpick={setCatalogSource} />
					{/if}
				</div>
				{#if row}
					<div class="head__sub">
						<span class="head__meta">
							{describeVersion(row.sourceVersionId)} · {formatLastPlayed(row.lastPlayed)}{row.totalSeconds > 60
								? ` · ${t('common.totalTime', { time: formatPlayTime(row.totalSeconds) })}`
								: ''}
						</span>
						<Menu label={t('instance.category.tip')} icon={Folder} text={categoryText} chip align="left">
							{#snippet children(close)}
								<div class="menu-caption">{t('instances.categories')}</div>
								{#each library.categories as cat (cat.categoryId)}
									<button type="button" class="menu-item" onclick={() => void toggleCategory(cat)}>
										{#if cat.rowIds.includes(row.rowId)}<Check size={15} />{:else}<Tag size={15} />{/if}
										{cat.label}
									</button>
								{/each}
								<button
									type="button"
									class="menu-item"
									onclick={() => {
										close();
										categoryDialog = { label: '', error: null };
									}}
								>
									<Plus size={15} /> {t('instances.newCategory')}
								</button>
							{/snippet}
						</Menu>
					</div>
				{/if}
			</div>
			{#if row}
				<TroubleMark {rowId} />
			<div class="head__tools">
				<button
					type="button"
					class="ui-icon-btn star"
					class:star--on={row.isFavorite}
					aria-pressed={row.isFavorite}
					aria-label={row.isFavorite ? t('instances.unfavorite') : t('instances.favorite')}
					use:tip={{ text: row.isFavorite ? t('instances.unfavorite') : t('instances.favorite'), side: 'bottom' }}
					onclick={toggleFavorite}
				>
					<Star size={16} fill={row.isFavorite ? 'currentColor' : 'none'} />
				</button>
				<button type="button" class="ui-icon-btn" aria-label={t('shortcut.menu')} use:tip={{ text: t('shortcut.menu'), side: 'bottom' }} onclick={() => (shortcutOpen = true)}>
					<MonitorUp size={16} />
				</button>
				{#if WORLD_CALL}
					<button type="button" class="ui-icon-btn" aria-label={t('worldCall.host.title')} use:tip={{ text: t('worldCall.host.title'), side: 'bottom' }} onclick={() => void worldHosting.open(row.rowId)}>
						<Users size={16} />
					</button>
				{/if}
				<button type="button" class="ui-icon-btn" aria-label={t('export.share')} use:tip={{ text: t('export.share'), side: 'bottom' }} onclick={() => (sharing = true)}>
					<Share2 size={16} />
				</button>
				<button type="button" class="ui-icon-btn" disabled={busy} aria-label={t('transfer.open')} use:tip={{ text: t('transfer.open'), side: 'bottom' }} onclick={() => (transferOpen = true)}>
					<ArrowLeftRight size={16} />
				</button>
				</div>
			<button type="button" class="ui-btn" onclick={() => void reveal()}>
					<FolderOpen size={15} /> {t('browse.explorer')}
				</button>
				<button type="button" class="ui-btn" onclick={() => openInstanceSettings(row.rowId)}>
					<SlidersHorizontal size={15} /> {t('instance.tab.settings')}
				</button>
				<button type="button" class="ui-btn ui-btn--accent ui-ears" disabled={busy} onclick={play}><span class="ui-ears__skin" aria-hidden="true"></span>
					<Play size={15} /> {t('common.play')}
				</button>
			{/if}
		</header>

		{#if nameError}<div class="ui-error" role="alert">{nameError}</div>{/if}
		<UpdateNotice {launcher} />
		{#key `${rowId}-${tab}`}
			<ShaderHelp {rowId} instance={label} place="instance" onfixed={() => fixes++} />
		{/key}

		<nav class="tabs">
			{#each tabs as x (x.id)}
				{@const Icon = x.icon}
				<button type="button" class="tab" class:tab--active={tab === x.id} onclick={() => (picked = x.id)}>
					<Icon size={15} />
					{x.label}
					{#if x.id === 'content' && updateCount > 0}<span class="tab__count">{updateCount}</span>{/if}
				</button>
			{/each}
			{#if row}
				<button
					type="button"
					class="tab lock"
					class:lock--on={row.locked}
					aria-pressed={!!row.locked}
					aria-label={lockTip}
					disabled={locking}
					use:tip={{ text: lockTip, side: 'left' }}
					onclick={() => void toggleLock()}
				>
					{#if row.locked}<Lock size={15} /> {t('instance.lock.on')}{:else}<LockOpen size={15} />{/if}
				</button>
			{/if}
		</nav>

		<div class="body">
			{#key `${rowId}-${tab}-${fixes}-${trouble.mended}-${at}`}
				{#if tab === 'content'}
					<InstanceContent {rowId} {modded} initial={requested.kind ?? null} {spot} bind:browsing={catalogKind} bind:folder={contentFolder} />
				{:else if tab === 'shots'}
					<InstanceShots {rowId} />
				{:else if tab === 'worlds'}
					<InstanceWorldsTab {rowId} {label} {busy} initial={requested.section ?? 'worlds'} onplay={row ? () => void play() : undefined} />
				{:else if tab === 'logs'}
					<InstanceLogs {rowId} />
				{:else}
					<InstanceFiles {rowId} {label} onexit={exit} />
				{/if}
			{/key}
		</div>
	{/if}
</div>

{#if sharing && rowId}
	<PackExportDialog {rowId} {label} onclose={() => (sharing = false)} />
{/if}

{#if shortcutOpen && row}
	<ShortcutDialog {row} onclose={() => (shortcutOpen = false)} />
{/if}

{#if categoryDialog}
	<Modal title={t('instances.newCategory')} onclose={() => (categoryDialog = null)}>
		<label class="ui-label">
			{t('instances.name')}
			<input class="ui-input" maxlength={CATEGORY_NAME_MAX} placeholder={t('instances.categoryPlaceholder')} bind:value={categoryDialog.label} use:focusOnMount />
		</label>
		{#if categoryDialog.error}<div class="ui-error">{categoryDialog.error}<ProxyFix text={categoryDialog.error} /></div>{/if}
		{#snippet actions()}
			<button type="button" class="ui-btn" onclick={() => (categoryDialog = null)}>{t('common.cancel')}</button>
			<button type="button" class="ui-btn ui-btn--accent" onclick={confirmCategory}>{t('common.create')}</button>
		{/snippet}
	</Modal>
{/if}

{#if transferOpen && rowId}
	<TransferDialog {rowId} onclose={() => (transferOpen = false)} />
{/if}

<style>
	.page {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
	}

	.head {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 12px;
	}

	.head__icon {
		flex-shrink: 0;
		width: 48px;
		height: 48px;
		border-radius: 12px;
		object-fit: cover;
	}

	.head__icon--empty {
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		color: var(--ui-text-muted);
	}

	.head__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.head__name {
		display: flex;
		align-items: center;
		gap: 14px;
		min-width: 0;
	}

	.head__title {
		margin: 0;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 20px;
		font-weight: 700;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.head__title--rename {
		margin: -2px 0 -2px -6px;
	}

	.head__rename {
		max-width: 100%;
		padding: 2px 6px;
		overflow: hidden;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: inherit;
		font: inherit;
		text-align: left;
		text-overflow: ellipsis;
		white-space: nowrap;
		cursor: text;
		transition: background-color 0.15s ease;
	}

	.head__rename:hover,
	.head__rename:focus-visible {
		background: var(--ui-surface-hover);
	}

	.head__input {
		min-width: 0;
		max-width: 420px;
		flex: 1;
		padding: 2px 8px;
		color: var(--ui-text-strong);
		font-size: 20px;
		font-weight: 700;
	}

	.head__tools {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 2px;
	}

	.head__tools .ui-icon-btn:not(.star--on):not(:hover) {
		color: var(--ui-text-soft);
	}

	.head__sub {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.head__sub :global(.menu) {
		flex-shrink: 0;
	}

	.head__meta {
		min-width: 0;
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 13px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.star--on {
		color: var(--ui-pixel-fg);
	}

	.tabs {
		display: flex;
		flex-shrink: 0;
		gap: 4px;
	}

	.tab {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		padding: 7px 12px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	.tab:hover {
		color: var(--ui-text-strong);
	}

	.lock {
		margin-left: auto;
		color: var(--ui-text-muted);
	}

	.lock--on,
	.lock--on:hover {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
		color: var(--ui-text-strong);
		font-weight: 700;
	}

	.tab__count {
		color: var(--ui-accent);
		font-size: 12px;
		font-weight: 600;
	}

	.tab--active,
	.tab--active:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-weight: 700;
	}

	.body {
		display: flex;
		flex: 1;
		flex-direction: column;
		min-height: 0;
	}

	.empty {
		color: var(--ui-text-muted);
	}
</style>
