<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import FilterChips, { type FilterChip } from './FilterChips.svelte';
	import { categoryName } from './labels';
	import { EMPTY_FILTERS, type CatalogFilters } from './types';

	let {
		filters,
		onfilters,
		locked = false,
		lockLoaders = false
	}: { filters: CatalogFilters; onfilters: (next: CatalogFilters) => void; locked?: boolean; lockLoaders?: boolean } = $props();

	type SetKey = 'versions' | 'categories' | 'excludeCategories' | 'loaders' | 'excludeLoaders' | 'exclusions';

	function drop(kind: SetKey, id: string) {
		const next = new Set(filters[kind]);
		next.delete(id);
		onfilters({ ...filters, [kind]: next });
	}

	const chips = $derived.by(() => {
		const out: FilterChip[] = [];
		const add = (kind: SetKey, label: (id: string) => string, excluded = false) => {
			for (const id of filters[kind]) out.push({ key: `${kind}:${id}`, label: label(id), excluded, onremove: () => drop(kind, id) });
		};
		if (!locked) add('versions', (v) => v);
		add('categories', categoryName);
		if (!locked || !lockLoaders) add('loaders', categoryName);
		if (filters.environment) {
			out.push({ key: 'environment', label: t(`filter.env.${filters.environment}`), onremove: () => onfilters({ ...filters, environment: '' }) });
		}
		if (filters.openSource) {
			out.push({ key: 'openSource', label: t('filter.openSource'), onremove: () => onfilters({ ...filters, openSource: false }) });
		}
		add('excludeCategories', categoryName, true);
		if (!locked || !lockLoaders) add('excludeLoaders', categoryName, true);
		add('exclusions', (id) => t(`disclosure.${id}`), true);
		return out;
	});
</script>

<FilterChips {chips} onclear={() => onfilters(EMPTY_FILTERS)} />
