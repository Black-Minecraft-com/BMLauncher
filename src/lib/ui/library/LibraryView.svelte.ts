import { t } from '#lib/i18n/index.svelte.ts';
import type { InstanceCategoryDto, InstanceListRowDto } from '#lib/packages/instances/index.ts';
import { displayName, splitVersionId } from '#lib/ui/home/describe.ts';
import { LibraryFilterSet, type LibraryFilter } from './libraryFilters.ts';
import { LibraryGrouping } from './libraryGrouping.ts';
import { LibraryOrder } from './libraryOrder.ts';
import { LibraryPrefs } from './libraryPrefs.svelte.ts';
import type { RowFacts, RowGroup } from './libraryTypes.ts';

export type FilterOption = { value: string; count: number; picked: boolean };

export class LibraryView {
	readonly prefs = new LibraryPrefs();
	query = $state('');
	filters = $state(new LibraryFilterSet());

	private readonly order = new LibraryOrder<InstanceListRowDto>((row) => this.factsOf(row));
	private readonly grouping = new LibraryGrouping<InstanceListRowDto>(
		(row) => this.factsOf(row),
		() => ({ vanilla: t('versions.vanillaName'), uncategorized: t('library.group.uncategorized') })
	);

	constructor(
		private readonly rowsOf: () => readonly InstanceListRowDto[],
		private readonly categoriesOf: () => readonly InstanceCategoryDto[]
	) {}

	factsOf(row: InstanceListRowDto): RowFacts {
		const parts = splitVersionId(row.sourceVersionId);
		return { name: displayName(row), loader: parts.loader, game: parts.game };
	}

	get visible(): InstanceListRowDto[] {
		const q = this.query.trim().toLowerCase();
		let list = this.passing(this.filters);
		if (q) {
			list = list.filter(
				(r) => this.factsOf(r).name.toLowerCase().includes(q) || r.sourceVersionId.toLowerCase().includes(q)
			);
		}
		return this.order.sort(list, this.prefs.sort, this.prefs.dir);
	}

	get groups(): RowGroup<InstanceListRowDto>[] {
		return this.grouping.group(this.visible, this.prefs.group, this.categoriesOf());
	}

	get loaderOptions(): FilterOption[] {
		const vanilla = t('versions.vanillaName');
		const all = this.distinct((r) => this.factsOf(r).loader ?? vanilla).sort((a, b) => a.localeCompare(b));
		return this.options('loader', all);
	}

	get gameOptions(): FilterOption[] {
		const all = this.distinct((r) => this.factsOf(r).game).sort((a, b) => b.localeCompare(a, undefined, { numeric: true }));
		return this.options('game', all);
	}

	get categoryOptions(): FilterOption[] {
		return this.options('category', this.categoriesOf().map((c) => c.categoryId));
	}

	get favoriteCount(): number {
		const others = this.filters.without({ kind: 'favorites' });
		return this.passing(others.with({ kind: 'favorites' })).length;
	}

	get emptyCategories(): InstanceCategoryDto[] {
		const known = new Set(this.rowsOf().map((r) => r.rowId));
		return this.categoriesOf().filter((c) => !c.rowIds.some((id) => known.has(id)));
	}

	categoriesOfRow(row: InstanceListRowDto): InstanceCategoryDto[] {
		return this.categoriesOf().filter((c) => c.rowIds.includes(row.rowId));
	}

	toggle(filter: LibraryFilter) {
		this.filters = this.filters.toggled(filter).fitted(filter.kind, (set) => this.passing(set).length);
	}

	remove(filter: LibraryFilter) {
		this.filters = this.filters.without(filter).fitted(filter.kind, (set) => this.passing(set).length);
	}

	only(filter: LibraryFilter) {
		this.filters = new LibraryFilterSet([filter]);
	}

	clearFilters() {
		this.filters = new LibraryFilterSet();
	}

	dropMissingCategories() {
		const known = new Set(this.categoriesOf().map((c) => c.categoryId));
		for (const f of this.filters.items) {
			if (f.kind === 'category' && !known.has(f.value)) this.remove(f);
		}
	}

	private passing(set: LibraryFilterSet): InstanceListRowDto[] {
		return set.apply(this.rowsOf(), (r) => this.factsOf(r), this.categoriesOf(), t('versions.vanillaName'));
	}

	private options(kind: 'loader' | 'game' | 'category', values: string[]): FilterOption[] {
		const counts = this.filters.valueCounts(kind, values, (set) => this.passing(set).length);
		return values
			.map((value) => ({ value, count: counts.get(value) ?? 0, picked: this.filters.has({ kind, value }) }))
			.filter((o) => o.picked || o.count > 0);
	}

	private distinct(pick: (row: InstanceListRowDto) => string): string[] {
		return [...new Set(this.rowsOf().map(pick))];
	}
}
