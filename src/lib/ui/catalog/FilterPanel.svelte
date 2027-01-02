<script lang="ts">
	import Checkbox from '../Checkbox.svelte';
	import { has, intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { Ban, Info, Monitor, Scale, Search, Server, X } from '@lucide/svelte';
	import Select from '../Select.svelte';
	import { tip } from '../tooltip';
	import FilterSection from './FilterSection.svelte';
	import FilterChip from './FilterChip.svelte';
	import FilterChipList from './FilterChipList.svelte';
	import { isListExpanded, setListExpanded } from './filterMemory.svelte';
	import { categoryInfo, categoryName } from './labels';
	import {
		EMPTY_FILTERS,
		SORTS,
		TYPE_LOADERS,
		exclusionsFor,
		filterCount,
		type CatalogFilters,
		type CategoryTag,
		type Environment,
		type GameVersionTag,
		type ProjectType
	} from './types';

	let {
		type,
		categories,
		gameVersions,
		filters,
		sort,
		onfilters,
		onsort,
		curseforge = false,
		locked = null
	}: {
		type: ProjectType;
		categories: CategoryTag[];
		gameVersions: GameVersionTag[];
		filters: CatalogFilters;
		sort: string;
		onfilters: (next: CatalogFilters) => void;
		onsort: (sort: string) => void;
		curseforge?: boolean;
		locked?: string | null;
	} = $props();

	const HEADER_ORDER = ['categories', 'features', 'resolutions', 'performance impact'];
	const VERSION_LIMIT = 7;
	const VERSION_MEMORY = 'gameVersion';

	let versionQuery = $state('');
	let dropped = $state<ReadonlySet<string>>(new Set());
	let cut = $state<ReadonlySet<string>>(new Set());

	const loaders = $derived(TYPE_LOADERS[type]);
	const lockLoaders = $derived(!!locked && type === 'mod');
	const showLoaders = $derived(loaders.length > 0 && !lockLoaders && (!curseforge || type === 'mod' || type === 'modpack'));
	const showVersions = $derived(!locked);
	const exclusionItems = $derived(exclusionsFor(type));
	const exclusionCount = $derived(
		exclusionItems.reduce((n, e) => n + (filters.exclusions.has(e.id) ? 1 : 0) + (e.children ?? []).filter((c) => filters.exclusions.has(c)).length, 0)
	);
	const showEnvironment = $derived(!curseforge && (type === 'mod' || type === 'modpack'));
	const total = $derived(
		filterCount(filters) - (locked ? filters.versions.size : 0) - (lockLoaders ? filters.loaders.size + filters.excludeLoaders.size : 0)
	);

	const groups = $derived.by(() => {
		const map = new Map<string, CategoryTag[]>();
		for (const c of categories) {
			if (!map.has(c.header)) map.set(c.header, []);
			map.get(c.header)!.push(c);
		}
		const label = (c: CategoryTag) => categoryName(c.name);
		return [...map.entries()]
			.sort(([a], [b]) => (HEADER_ORDER.indexOf(a) + 99) % 99 - ((HEADER_ORDER.indexOf(b) + 99) % 99))
			.map(([header, list]) => ({
				header,
				title: has(`header.${header}`) ? t(`header.${header}`) : header,
				list: [...list].sort((a, b) => label(a).localeCompare(label(b), intlTag())),
				count: list.filter((c) => filters.categories.has(c.name) || filters.excludeCategories.has(c.name)).length
			}));
	});

	const allVersions = $derived(isListExpanded('allVersions'));
	const versionNeedle = $derived(versionQuery.trim().toLowerCase());

	const versionMatches = $derived(
		gameVersions.filter(
			(v) => (allVersions || v.release || filters.versions.has(v.version)) && (!versionNeedle || v.version.toLowerCase().includes(versionNeedle))
		)
	);

	const versionsCollapsible = $derived(!versionNeedle && versionMatches.length > VERSION_LIMIT + 1);
	const versionsExpanded = $derived(versionsCollapsible && isListExpanded(VERSION_MEMORY));
	const versionsShown = $derived(
		versionsCollapsible && !versionsExpanded
			? versionMatches.filter((v, i) => i < VERSION_LIMIT || filters.versions.has(v.version))
			: versionMatches
	);

	function without(set: ReadonlySet<string>, id: string): Set<string> {
		const next = new Set(set);
		next.delete(id);
		return next;
	}

	function withId(set: ReadonlySet<string>, id: string): Set<string> {
		return new Set(set).add(id);
	}

	function include(kind: 'categories' | 'loaders', id: string) {
		const ex = kind === 'categories' ? 'excludeCategories' : 'excludeLoaders';
		const on = filters[kind].has(id);
		onfilters({ ...filters, [kind]: on ? without(filters[kind], id) : withId(filters[kind], id), [ex]: without(filters[ex], id) });
	}

	function exclude(kind: 'categories' | 'loaders', id: string) {
		const ex = kind === 'categories' ? 'excludeCategories' : 'excludeLoaders';
		const on = filters[ex].has(id);
		onfilters({ ...filters, [ex]: on ? without(filters[ex], id) : withId(filters[ex], id), [kind]: without(filters[kind], id) });
	}

	function toggleVersion(v: string) {
		onfilters({ ...filters, versions: filters.versions.has(v) ? without(filters.versions, v) : withId(filters.versions, v) });
	}

	function setEnvironment(e: Environment) {
		onfilters({ ...filters, environment: filters.environment === e ? '' : e });
	}

	function toggleExclusion(id: string) {
		onfilters({ ...filters, exclusions: filters.exclusions.has(id) ? without(filters.exclusions, id) : withId(filters.exclusions, id) });
	}

	function measure(node: HTMLElement, id: string) {
		const check = () => {
			const over = node.scrollWidth > node.clientWidth;
			if (over !== cut.has(id)) cut = over ? withId(cut, id) : without(cut, id);
		};
		node.addEventListener('mouseenter', check);
		node.addEventListener('focus', check);
		return {
			update(next: string) {
				id = next;
			},
			destroy() {
				node.removeEventListener('mouseenter', check);
				node.removeEventListener('focus', check);
			}
		};
	}

	function toggleDrop(id: string) {
		dropped = dropped.has(id) ? without(dropped, id) : withId(dropped, id);
	}

	function reset() {
		versionQuery = '';
		onfilters(EMPTY_FILTERS);
	}
</script>

{#snippet banLead()}<Ban size={15} />{/snippet}
{#snippet scaleLead()}<Scale size={15} />{/snippet}
{#snippet monitorLead()}<Monitor size={15} />{/snippet}
{#snippet serverLead()}<Server size={15} />{/snippet}

<aside class="panel" data-pad-filters>
	<div class="plain">
		<Select value={sort} label={t('catalog.sort')} options={SORTS.map((s) => ({ value: s.id, label: t(s.label) }))} onchange={onsort} />
	</div>

	{#if total > 0}
		<button type="button" class="reset" onclick={reset}><X size={14} /> {t('filter.reset')}</button>
	{/if}

	{#if locked}
		<p class="locked">{locked}</p>
	{/if}

	{#if showVersions || showLoaders || showEnvironment}
	<div class="card ui-glass">
		{#if showVersions}
		<FilterSection plain id="gameVersion" title={t('filter.gameVersion')} count={filters.versions.size}>
			<div class="versions-box">
				<label class="search">
					<Search size={15} />
					<input class="search__input" type="search" placeholder={t('filter.versionSearch')} bind:value={versionQuery} />
				</label>
				{#if versionMatches.length}
					<div class="versions" class:versions--scroll={!versionsCollapsible || versionsExpanded}>
						{#each versionsShown as v (v.version)}
							<button
								type="button"
								class="vchip"
								class:vchip--on={filters.versions.has(v.version)}
								aria-pressed={filters.versions.has(v.version)}
								use:measure={v.version}
								use:tip={{ text: cut.has(v.version) ? v.version : '', side: 'top' }}
								onclick={() => toggleVersion(v.version)}
							>
								{v.version}
							</button>
						{/each}
						{#if versionsCollapsible && !versionsExpanded}
							<button type="button" class="more" aria-expanded="false" onclick={() => setListExpanded(VERSION_MEMORY, true)}>
								{t('filter.more')}
							</button>
						{/if}
					</div>
				{:else}
					<p class="note">{gameVersions.length ? t('common.nothingFound') : t('versions.loading')}</p>
				{/if}
				{#if versionsExpanded || versionNeedle || !versionsCollapsible}
					<div class="versions-foot">
						<Checkbox checked={allVersions} onchange={(v) => setListExpanded('allVersions', v)}>{t('filter.showAllVersions')}</Checkbox>
						{#if versionsExpanded}
							<button type="button" class="more" aria-expanded="true" onclick={() => setListExpanded(VERSION_MEMORY, false)}>
								{t('filter.less')}
							</button>
						{/if}
					</div>
				{/if}
			</div>
		</FilterSection>
		{/if}

		{#if showLoaders}
			<FilterSection plain id={`${type}:loader`} title={t('filter.loader')} count={filters.loaders.size + filters.excludeLoaders.size}>
				<FilterChipList
					items={loaders}
					limit={3}
					memory="loader"
					id={(l) => l}
					pinned={(l) => filters.loaders.has(l) || filters.excludeLoaders.has(l)}
				>
					{#snippet chip(l)}
						<FilterChip
							label={categoryName(l)}
							icon={categoryInfo(l)?.icon ?? ''}
							selected={filters.loaders.has(l)}
							excluded={filters.excludeLoaders.has(l)}
							oninclude={() => include('loaders', l)}
							onexclude={curseforge ? undefined : () => exclude('loaders', l)}
						/>
					{/snippet}
				</FilterChipList>
			</FilterSection>
		{/if}

		{#if showEnvironment}
			<FilterSection plain id="environment" title={t('filter.environment')} count={filters.environment ? 1 : 0}>
				<div class="row">
					<FilterChip
						label={t('filter.env.client')}
						lead={monitorLead}
						selected={filters.environment === 'client'}
						oninclude={() => setEnvironment('client')}
					/>
					<FilterChip
						label={t('filter.env.server')}
						lead={serverLead}
						selected={filters.environment === 'server'}
						oninclude={() => setEnvironment('server')}
					/>
				</div>
			</FilterSection>
		{/if}
	</div>
	{/if}

	{#if groups.length}
		<div class="card ui-glass">
			{#each groups as g (g.header)}
				<FilterSection plain id={`${type}:${g.header}`} title={g.title} count={g.count}>
					<FilterChipList
						items={g.list}
						limit={8}
						memory={`cat:${g.header}`}
						id={(c) => c.name}
						pinned={(c) => filters.categories.has(c.name) || filters.excludeCategories.has(c.name)}
					>
						{#snippet chip(c)}
							<FilterChip
								label={categoryName(c.name)}
								icon={categoryInfo(c.name)?.icon ?? ''}
								selected={filters.categories.has(c.name)}
								excluded={filters.excludeCategories.has(c.name)}
								oninclude={() => include('categories', c.name)}
								onexclude={curseforge ? undefined : () => exclude('categories', c.name)}
							/>
						{/snippet}
					</FilterChipList>
				</FilterSection>
			{/each}
		</div>
	{/if}

	{#if !curseforge}
		<FilterSection id="advanced" title={t('filter.advanced')} count={exclusionCount + (filters.openSource ? 1 : 0)}>
			<div class="advanced">
				<div>
					<h4 class="sub">{t('filter.aboutProject')}</h4>
					<div class="row">
						<FilterChip
							label={t('filter.osi')}
							lead={scaleLead}
							selected={filters.openSource}
							oninclude={() => onfilters({ ...filters, openSource: !filters.openSource })}
						/>
					</div>
				</div>
				<div>
					<h4 class="sub">{t('filter.authorMarks')}</h4>
					<p class="hint"><Info size={14} /> <span>{t('filter.exclusionsHint')}</span></p>
					<div class="row">
						{#each exclusionItems as e (e.id)}
							{@const childOn = (e.children ?? []).some((c) => filters.exclusions.has(c))}
							<FilterChip
								label={t(`disclosure.${e.id}`)}
								lead={banLead}
								excluded={filters.exclusions.has(e.id)}
								strike={false}
								partial={childOn}
								oninclude={() => toggleExclusion(e.id)}
								open={dropped.has(e.id)}
								onopen={e.children ? () => toggleDrop(e.id) : undefined}
							/>
							{#if e.children && dropped.has(e.id)}
								<div class="drop">
									{#each e.children as c (c)}
										<FilterChip
											label={t(`disclosure.${c}`)}
											lead={filters.exclusions.has(c) ? banLead : undefined}
											excluded={filters.exclusions.has(c)}
											strike={false}
											oninclude={() => toggleExclusion(c)}
										/>
									{/each}
								</div>
							{/if}
						{/each}
					</div>
				</div>
			</div>
		</FilterSection>
	{/if}
</aside>

<style>
	.panel {
		display: flex;
		flex-direction: column;
		gap: 10px;
		width: 256px;
		flex-shrink: 0;
		padding: 2px 4px 12px 2px;
		overflow-y: auto;
		scrollbar-width: none;
	}

	.plain {
		flex-shrink: 0;
	}

	.locked {
		flex-shrink: 0;
		margin: 0;
		padding: 0 4px;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.4;
	}

	.card {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 18px;
		padding: 14px;
		border-radius: var(--ui-radius);
	}

	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.versions-box {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.search {
		display: flex;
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
		padding: 8px 0;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
	}

	.versions {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 6px;
	}

	.versions--scroll {
		max-height: 224px;
		padding-right: 2px;
		overflow-y: auto;
		scrollbar-width: thin;
	}

	.vchip {
		height: 28px;
		min-width: 0;
		padding: 0 4px;
		overflow: hidden;
		border: 0;
		border-radius: 9px;
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		font-weight: 600;
		text-overflow: ellipsis;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease;
	}

	.vchip:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.vchip--on,
	.vchip--on:hover {
		background: color-mix(in srgb, var(--ui-accent) 22%, var(--ui-chip));
		color: var(--ui-text-strong);
	}

	.more {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 28px;
		padding: 0 8px;
		border: 0;
		background: transparent;
		color: var(--ui-text-muted);
		font: inherit;
		font-size: 13px;
		font-weight: 600;
		cursor: pointer;
		transition: color 0.12s ease;
	}

	.more:hover {
		color: var(--ui-text-strong);
	}

	.versions-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.advanced {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.sub {
		margin: 0 0 8px;
		color: var(--ui-text-soft);
		font-size: 13px;
		font-weight: 600;
	}

	.hint {
		display: flex;
		gap: 6px;
		margin: 0 0 8px;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.4;
	}

	.hint :global(svg) {
		flex-shrink: 0;
		margin-top: 1px;
	}

	.drop {
		display: flex;
		flex-basis: 100%;
		flex-wrap: wrap;
		gap: 6px;
		margin-left: 8px;
		padding: 2px 0 2px 12px;
		box-shadow: inset 1.5px 0 0 color-mix(in srgb, var(--ui-text-muted) 35%, transparent);
	}

	.note {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.reset {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		gap: 6px;
		padding: 7px 10px;
		border: 0;
		border-radius: 10px;
		background: color-mix(in srgb, var(--ui-danger) 12%, transparent);
		color: var(--ui-danger);
		font: inherit;
		font-size: 13px;
		font-weight: 600;
		cursor: pointer;
	}

	.reset:hover {
		background: color-mix(in srgb, var(--ui-danger) 18%, transparent);
	}
</style>
