<script lang="ts">
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import ProxyNotice from '#lib/ui/ProxyNotice.svelte';
	import { i18n, t } from '#lib/i18n/index.svelte.ts';
	import { onMount, tick, untrack } from 'svelte';
	import { page } from '$app/state';
	import { Search } from '@lucide/svelte';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import { library } from '#lib/ui/library.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Pagination from '#lib/ui/catalog/Pagination.svelte';
	import { formatCount, type GameVersionTag } from '#lib/ui/catalog/types.ts';
	import ServerCard from '#lib/ui/servers/ServerCard.svelte';
	import ServerFilterPanel from '#lib/ui/servers/ServerFilterPanel.svelte';
	import ServerActiveFilters from '#lib/ui/servers/ServerActiveFilters.svelte';
	import ServerView, { type ServerFilterKind } from '#lib/ui/servers/ServerView.svelte';
	import WorldCallCard from '#lib/ui/worldcall/WorldCallCard.svelte';
	import UpdateNotice from '#lib/ui/UpdateNotice.svelte';
	import { serverLauncher } from '#lib/ui/servers/serverPlay.svelte.ts';
	import CatalogEmpty from '#lib/ui/catalog/CatalogEmpty.svelte';
	import ListSkeleton from '#lib/ui/catalog/ListSkeleton.svelte';
	import { serversMemory } from '#lib/ui/catalog/catalogMemory.ts';
	import { restoreScroll } from '#lib/ui/catalog/sessionMemory.ts';
	import {
		emptyServerFilters,
		languageForLocale,
		loadServerFilters,
		saveServerFilters,
		type ServerFilters,
		type ServerDetails,
		type ServerHit,
		type ServerPage
	} from '#lib/ui/servers/types.ts';

	const defaultLanguage = $derived(languageForLocale(i18n.locale));

	let filters = $state<ServerFilters>(emptyServerFilters(null));
	let sort = $state('players');
	let query = $state('');
	let debounced = $state('');
	let gameVersions = $state<GameVersionTag[]>([]);
	let result = $state<ServerPage>({ hits: [], total: 0, page: 1, pages: 1 });
	let loading = $state(true);
	let error = $state<string | null>(null);
	let scroller = $state<HTMLElement | null>(null);
	let ready = $state(false);
	let viewing = $state<ServerHit | null>(null);
	let listScroll = 0;
	let scrollTop = 0;
	let skipKey: string | null = null;
	let requestId = 0;
	let timer: ReturnType<typeof setTimeout> | undefined;

	const account = $derived(library.account);
	const offlineOnly = $derived(!!account && account.kind !== 'microsoft');
	const OFFLINE = 'offline-mode';
	let seenOffline: boolean | null = null;
	const showsOfflineOnly = $derived(filters.categories.has(OFFLINE));
	const filtered = $derived(
		filters.categories.size + filters.excludeCategories.size + filters.regions.size + filters.versions.size > 0
	);

	async function search(page: number) {
		if (!isTauriAvailable()) return;
		const id = ++requestId;
		loading = true;
		error = null;
		try {
			const next = await invoke<ServerPage>('servers_search', {
				request: {
					query: debounced,
					page,
					sort,
					categories: [...filters.categories],
					excludeCategories: [...filters.excludeCategories],
					regions: [...filters.regions],
					languages: [...filters.languages],
					gameVersions: [...filters.versions],
					offlineOnly: false
				}
			});
			if (id !== requestId) return;
			result = next;
			scroller?.scrollTo({ top: 0 });
		} catch (e) {
			if (id === requestId) error = e instanceof Error ? e.message : String(e);
		} finally {
			if (id === requestId) loading = false;
		}
	}

	function loadGameVersions() {
		void invoke<GameVersionTag[]>('content_game_versions')
			.then((v) => (gameVersions = v))
			.catch(() => (gameVersions = []));
	}

	function retry() {
		if (!gameVersions.length) loadGameVersions();
		void search(1);
	}

	function searchKey(): string {
		return JSON.stringify([[...filters.categories], [...filters.excludeCategories], [...filters.regions], [...filters.languages], [...filters.versions], sort, debounced]);
	}

	$effect(() => {
		if (!ready || !library.ready) return;
		void filters;
		void sort;
		void debounced;
		untrack(() => {
			const key = searchKey();
			const skip = key === skipKey;
			skipKey = null;
			if (!skip) void search(1);
		});
	});

	async function openServer(s: ServerHit) {
		listScroll = scroller?.scrollTop ?? 0;
		viewing = s;
		await tick();
		scroller?.scrollTo({ top: 0 });
	}

	async function closeServer() {
		viewing = null;
		await restoreScroll(scroller, listScroll);
	}

	async function filterBy(kind: ServerFilterKind, value: string) {
		clearTimeout(timer);
		query = '';
		debounced = '';
		const only = new Set([value]);
		setFilters({
			categories: kind === 'categories' ? only : new Set(),
			excludeCategories: new Set(),
			regions: kind === 'regions' ? only : new Set(),
			languages: kind === 'languages' ? only : filters.languages,
			versions: kind === 'versions' ? only : new Set()
		});
		viewing = null;
		listScroll = 0;
		await tick();
		scroller?.scrollTo({ top: 0 });
	}

	function clearQuery() {
		clearTimeout(timer);
		query = '';
		debounced = '';
	}

	function resetFilters() {
		setFilters({ ...filters, categories: new Set(), excludeCategories: new Set(), regions: new Set(), versions: new Set() });
	}

	function restore(): boolean {
		const saved = serversMemory.read();
		if (!saved) return false;
		query = saved.query;
		debounced = saved.query.trim();
		sort = saved.sort;
		filters = saved.filters;
		result = saved.result;
		viewing = saved.viewing;
		listScroll = saved.listScroll;
		scrollTop = saved.scroll;
		loading = false;
		if (saved.result.hits.length > 0) skipKey = searchKey();
		void restoreScroll(scroller, saved.scroll);
		return true;
	}

	function remember() {
		serversMemory.write({ query, sort, filters, result, viewing, listScroll, scroll: scrollTop });
	}

	$effect(() => {
		if (!ready || !library.ready) return;
		const offline = offlineOnly;
		if (offline === seenOffline) return;
		const first = seenOffline === null;
		seenOffline = offline;
		untrack(() => {
			const has = filters.categories.has(OFFLINE) || filters.excludeCategories.has(OFFLINE);
			if (offline && !has) setFilters({ ...filters, categories: new Set(filters.categories).add(OFFLINE) });
			else if (!offline && !first && filters.categories.has(OFFLINE)) {
				const categories = new Set(filters.categories);
				categories.delete(OFFLINE);
				setFilters({ ...filters, categories });
			}
		});
	});

	function setFilters(next: ServerFilters) {
		filters = next;
		saveServerFilters(next);
	}

	function onQuery() {
		clearTimeout(timer);
		timer = setTimeout(() => (debounced = query.trim()), 350);
	}

	onMount(() => {
		if (!restore()) filters = loadServerFilters() ?? emptyServerFilters(defaultLanguage);
		ready = true;
		const openId = page.url.searchParams.get('open');
		if (openId && isTauriAvailable()) {
			void invoke<ServerDetails>('servers_details', { projectId: openId })
				.then((d) => void openServer(d.server))
				.catch(() => {});
		}
		loadGameVersions();
		return () => {
			clearTimeout(timer);
			remember();
		};
	});
</script>

<div class="page">
	<header class="head">
		<h1 class="head__title">{t('nav.servers')}</h1>
	</header>

	<div class="body">
		<div class="results" bind:this={scroller} onscroll={() => (scrollTop = scroller?.scrollTop ?? 0)}>
			<UpdateNotice launcher={serverLauncher} />
			{#if viewing}
				{#key viewing.projectId}
					<ServerView hit={viewing} onback={closeServer} onfilter={filterBy} />
				{/key}
			{:else}
			<WorldCallCard />
			<div class="searchbar">
				<label class="search">
					<Search size={16} />
					<input class="search__input" type="search" placeholder={t('servers.search')} bind:value={query} oninput={onQuery} />
				</label>
				<span class="count" class:count--loading={loading}>
					{loading ? t('catalog.searching') : t('servers.found', { count: formatCount(result.total) })}
				</span>
			</div>

			<ServerActiveFilters {filters} onfilters={setFilters} />

			{#if offlineOnly}
				<PixelSays>{showsOfflineOnly ? t('servers.pixel.offline') : t('servers.pixel.offlineAll')}</PixelSays>
			{/if}

			<ProxyNotice />
			{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} onretry={retry} /></div>{/if}

			{#if loading && result.hits.length === 0}
				<ListSkeleton count={5} />
			{:else if result.hits.length === 0}
				{#if !error}
					<CatalogEmpty
						{query}
						{filtered}
						note={filters.languages.size > 0 ? t('servers.pixel.emptyLanguage') : ''}
						onclearquery={clearQuery}
						onreset={resetFilters}
					/>
				{/if}
			{:else}
				<Pagination top page={result.page} pages={result.pages} onpage={(p) => search(p)} />
				<div class="list" class:list--dim={loading}>
					{#each result.hits as s, i (`${s.projectId}-${i}`)}
						<ServerCard server={s} index={i} onview={() => openServer(s)} />
					{/each}
				</div>
				<Pagination page={result.page} pages={result.pages} onpage={(p) => search(p)} />
			{/if}
			{/if}
		</div>

		{#if !viewing}
			<ServerFilterPanel {filters} {sort} {gameVersions} {defaultLanguage} onfilters={setFilters} onsort={(s) => (sort = s)} />
		{/if}
	</div>
</div>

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

	.head__title {
		flex: 1;
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 20px;
		font-weight: 700;
	}

	.body {
		display: flex;
		flex: 1;
		gap: 18px;
		min-height: 0;
	}

	.results {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
		padding: 2px 4px 16px 2px;
		overflow-y: auto;
		scrollbar-width: none;
	}

	.searchbar {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.search {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 8px;
		padding: 0 12px;
		border-radius: 10px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
	}

	.search__input {
		flex: 1;
		min-width: 0;
		padding: 9px 0;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 14px;
	}

	.count {
		color: var(--ui-text-muted);
		font-size: 12px;
		white-space: nowrap;
	}

	.count--loading {
		color: var(--ui-accent);
	}

	.list {
		display: flex;
		flex-direction: column;
		gap: 10px;
		transition: opacity 0.15s ease;
	}

	.list--dim {
		opacity: 0.55;
	}
</style>
