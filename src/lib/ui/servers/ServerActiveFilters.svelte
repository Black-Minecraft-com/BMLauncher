<script lang="ts">
	import { has, intlTag, t } from '#lib/i18n/index.svelte.ts';
	import FilterChips, { type FilterChip } from '../catalog/FilterChips.svelte';
	import { categoryName } from '../catalog/labels';
	import { emptyServerFilters, languageName, type ServerFilters } from './types';

	let { filters, onfilters }: { filters: ServerFilters; onfilters: (next: ServerFilters) => void } = $props();

	type SetKey = keyof ServerFilters;

	function drop(kind: SetKey, id: string) {
		const next = new Set(filters[kind]);
		next.delete(id);
		onfilters({ ...filters, [kind]: next });
	}

	const chips = $derived.by(() => {
		const intl = intlTag();
		const out: FilterChip[] = [];
		const add = (kind: SetKey, label: (id: string) => string, excluded = false) => {
			for (const id of filters[kind]) out.push({ key: `${kind}:${id}`, label: label(id), excluded, onremove: () => drop(kind, id) });
		};
		add('languages', (id) => languageName(id, intl));
		add('versions', (v) => v);
		add('categories', categoryName);
		add('regions', (r) => (has(`server.region.${r}`) ? t(`server.region.${r}`) : r));
		add('excludeCategories', categoryName, true);
		return out;
	});
</script>

<FilterChips {chips} onclear={() => onfilters(emptyServerFilters(null))} />
