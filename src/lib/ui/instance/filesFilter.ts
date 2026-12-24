export type NamedEntry = { name: string };

export function filterByName<T extends NamedEntry>(entries: readonly T[], query: string): readonly T[] {
	const q = query.trim().toLowerCase();
	if (!q) return entries;
	return entries.filter((e) => e.name.toLowerCase().includes(q));
}
