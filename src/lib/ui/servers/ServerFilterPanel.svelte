<script lang="ts">
	import { has, intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { Search, X } from '@lucide/svelte';
	import Select from '../Select.svelte';
	import FilterSection from '../catalog/FilterSection.svelte';
	import FilterOption from '../catalog/FilterOption.svelte';
	import { categoryName } from '../catalog/labels';
	import type { GameVersionTag } from '../catalog/types';
	import { SERVER_GROUPS, SERVER_LANGUAGES, SERVER_REGIONS } from './serverCategories';
	import { SERVER_SORTS, languageName, type ServerFilters } from './types';

	let {
		filters,
		sort,
		gameVersions,
		defaultLanguage,
		onfilters,
		onsort
	}: {
		filters: ServerFilters;
		sort: string;
		gameVersions: GameVersionTag[];
		defaultLanguage: string;
		onfilters: (next: ServerFilters) => void;
		onsort: (sort: string) => void;
	} = $props();

	const groupTitle: Record<string, string> = {
		type: 'filter.type',
		features: 'filter.features',
		gameplay: 'filter.gameplay',
		config: 'filter.config',
		community: 'filter.community'
	};

	let langQuery = $state('');
	let allLangs = $state(false);
	let versionQuery = $state('');

	const groups = SERVER_GROUPS;
	const intl = $derived(intlTag());
	const languages = $derived.by(() => {
		const q = langQuery.trim().toLowerCase();
		const pinned = new Set([defaultLanguage, 'en', ...filters.languages]);
		const list = SERVER_LANGUAGES.filter((id) => (q || allLangs ? true : pinned.has(id))).map((id) => ({ id, name: languageName(id, intl) }));
		const filtered = q ? list.filter((l) => l.name.toLowerCase().includes(q) || l.id.includes(q)) : list;
		return filtered.sort((a, b) => Number(pinned.has(b.id)) - Number(pinned.has(a.id)) || a.name.localeCompare(b.name, intl));
	});
	const versionList = $derived.by(() => {
		const q = versionQuery.trim().toLowerCase();
		return gameVersions.filter((v) => (v.release || filters.versions.has(v.version)) && (!q || v.version.includes(q)));
	});
	const total = $derived(
		filters.categories.size + filters.excludeCategories.size + filters.regions.size + filters.versions.size
	);

	function without(set: ReadonlySet<string>, id: string): Set<string> {
		const next = new Set(set);
		next.delete(id);
		return next;
	}

	function toggle(set: ReadonlySet<string>, id: string): Set<string> {
		return set.has(id) ? without(set, id) : new Set(set).add(id);
	}

	function include(id: string) {
		onfilters({ ...filters, categories: toggle(filters.categories, id), excludeCategories: without(filters.excludeCategories, id) });
	}

	function exclude(id: string) {
		onfilters({ ...filters, excludeCategories: toggle(filters.excludeCategories, id), categories: without(filters.categories, id) });
	}

	function reset() {
		onfilters({ ...filters, categories: new Set(), excludeCategories: new Set(), regions: new Set(), versions: new Set() });
	}
</script>

<aside class="panel">
	<div class="plain">
		<Select value={sort} label={t('catalog.sort')} options={SERVER_SORTS.map((s) => ({ value: s.id, label: t(s.label) }))} onchange={onsort} />
	</div>

	{#if total > 0}
		<button type="button" class="reset" onclick={reset}><X size={14} /> {t('filter.reset')}</button>
	{/if}

	<FilterSection id="server:language" title={t('filter.language')} count={filters.languages.size}>
		<label class="search">
			<Search size={14} />
			<input class="search__input" type="search" placeholder={t('servers.langSearch')} bind:value={langQuery} />
		</label>
		<div class="scroll">
			{#each languages as l (l.id)}
				<FilterOption label={l.name} selected={filters.languages.has(l.id)} oninclude={() => onfilters({ ...filters, languages: toggle(filters.languages, l.id) })} />
			{/each}
		</div>
		{#if !langQuery}
			<button type="button" class="more" onclick={() => (allLangs = !allLangs)}>
				{allLangs ? t('common.collapse') : t('servers.allLanguages')}
			</button>
		{/if}
	</FilterSection>

	<FilterSection id="server:version" title={t('filter.gameVersion')} count={filters.versions.size}>
		<label class="search">
			<Search size={14} />
			<input class="search__input" type="search" placeholder={t('filter.versionSearch')} bind:value={versionQuery} />
		</label>
		<div class="scroll">
			{#each versionList as v (v.version)}
				<FilterOption label={v.version} selected={filters.versions.has(v.version)} oninclude={() => onfilters({ ...filters, versions: toggle(filters.versions, v.version) })} />
			{/each}
		</div>
	</FilterSection>

	{#each groups as g (g.id)}
		<FilterSection
			id={`server:${g.id}`}
			title={t(groupTitle[g.id])}
			count={g.items.filter((c) => filters.categories.has(c.id) || filters.excludeCategories.has(c.id)).length}
		>
			<div class="options">
				{#each g.items as c (c.id)}
					<FilterOption
						label={categoryName(c.id)}
						icon={c.icon}
						selected={filters.categories.has(c.id)}
						excluded={filters.excludeCategories.has(c.id)}
						oninclude={() => include(c.id)}
						onexclude={() => exclude(c.id)}
					/>
				{/each}
			</div>
		</FilterSection>
	{/each}

	<FilterSection id="server:region" title={t('filter.region')} count={filters.regions.size}>
		<div class="options">
			{#each SERVER_REGIONS as r (r)}
				<FilterOption
					label={has(`server.region.${r}`) ? t(`server.region.${r}`) : r}
					selected={filters.regions.has(r)}
					oninclude={() => onfilters({ ...filters, regions: toggle(filters.regions, r) })}
				/>
			{/each}
		</div>
	</FilterSection>
</aside>

<style>
	.panel {
		display: flex;
		flex-direction: column;
		gap: 10px;
		width: 240px;
		flex-shrink: 0;
		padding: 2px 4px 12px 2px;
		overflow-y: auto;
		scrollbar-width: none;
	}

	.plain {
		flex-shrink: 0;
	}

	.options,
	.scroll {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.scroll {
		max-height: 220px;
		overflow-y: auto;
		scrollbar-width: none;
	}

	.search {
		display: flex;
		align-items: center;
		gap: 6px;
		margin: 0 0 6px;
		padding: 0 10px;
		border-radius: 8px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
	}

	.search__input {
		flex: 1;
		min-width: 0;
		padding: 6px 0;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
	}

	.more {
		margin-top: 6px;
		padding: 4px 8px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-accent);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.more:hover {
		background: var(--ui-surface-hover);
	}

	.reset {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		gap: 6px;
		padding: 7px 10px;
		border: 0;
		border-radius: 8px;
		background: color-mix(in srgb, var(--ui-danger) 12%, transparent);
		color: var(--ui-danger);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	.reset:hover {
		background: color-mix(in srgb, var(--ui-danger) 18%, transparent);
	}
</style>
