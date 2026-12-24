import { SERVER_GROUPS } from './serverCategories';

const ICONS = new Map(SERVER_GROUPS.flatMap((g) => g.items.map((c) => [c.id, c.icon] as const)));

export function serverCategoryIcon(id: string): string {
	return ICONS.get(id) ?? '';
}
