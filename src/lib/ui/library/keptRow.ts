import type { InstanceListRowDto } from '#lib/packages/instances/index.ts';

export type Kept = 'favorite' | 'locked';

export function keptBy(row: Pick<InstanceListRowDto, 'isFavorite' | 'locked'>): Kept | null {
	if (row.isFavorite) return 'favorite';
	return row.locked ? 'locked' : null;
}

export function pickedRows<T extends Pick<InstanceListRowDto, 'rowId' | 'isFavorite' | 'locked'>>(shown: readonly T[], ids: ReadonlySet<string>): T[] {
	return shown.filter((row) => ids.has(row.rowId) && !keptBy(row));
}
