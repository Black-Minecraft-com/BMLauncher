import type { ServerFilters, ServerHit, ServerPage } from '../servers/types';
import { SessionMemory } from './sessionMemory';
import type { CatalogFilters, CategoryTag, GameVersionTag, Hit, InstalledProject, ProjectType, SearchPage } from './types';

export type ModsSnapshot = {
	source: string;
	rowId: string;
	type: ProjectType;
	query: string;
	sort: string;
	filters: CatalogFilters;
	result: SearchPage;
	installed: ReadonlyMap<string, InstalledProject>;
	categories: CategoryTag[];
	gameVersions: GameVersionTag[];
	viewing: Hit | null;
	listScroll: number;
	scroll: number;
};

export type ServersSnapshot = {
	query: string;
	sort: string;
	filters: ServerFilters;
	result: ServerPage;
	viewing: ServerHit | null;
	listScroll: number;
	scroll: number;
};

export type PacksSnapshot = {
	source: string;
	kind: string;
	query: string;
	snapshots: boolean;
	filters: CatalogFilters;
	sort: string;
	result: SearchPage;
	scroll: number;
};

export const modsMemory = new SessionMemory<ModsSnapshot>();
export const serversMemory = new SessionMemory<ServersSnapshot>();
export const packsMemory = new SessionMemory<PacksSnapshot>();

export function filtersKey(f: CatalogFilters): string {
	const sorted = (s: ReadonlySet<string>) => [...s].sort();
	return JSON.stringify([
		sorted(f.categories),
		sorted(f.excludeCategories),
		sorted(f.versions),
		sorted(f.loaders),
		sorted(f.excludeLoaders),
		f.environment,
		f.openSource,
		sorted(f.exclusions)
	]);
}
