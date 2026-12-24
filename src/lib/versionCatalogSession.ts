import type { MinecraftVersionBriefDto, VanillaCatalogDto } from '#lib/packages/home/domain/types.ts';

let sessionCatalog: VanillaCatalogDto | MinecraftVersionBriefDto[] | null = null;

export function getCachedVersionCatalog(): VanillaCatalogDto | null {
	const s = sessionCatalog;
	if (s === null) return null;
	if (Array.isArray(s)) {
		return s.length === 0 ? null : { versions: s };
	}
	return s;
}

export function setCachedVersionCatalog(next: VanillaCatalogDto | MinecraftVersionBriefDto[]): void {
	sessionCatalog = next;
}
