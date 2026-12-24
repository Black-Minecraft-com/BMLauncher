import { intlTag, t } from '#lib/i18n/index.svelte.ts';

export type ProjectType = 'mod' | 'modpack' | 'resourcepack' | 'shader' | 'datapack';

export type Hit = {
	projectId: string;
	slug: string;
	title: string;
	description: string;
	author: string;
	iconUrl: string | null;
	downloads: number;
	follows: number;
	categories: string[];
	updated: string;
	gallery: string | null;
	color: number | null;
};

export type SearchPage = { hits: Hit[]; total: number; page: number; pages: number };

export type CategoryTag = { name: string; header: string; icon: string; label?: string };

export type CardState = 'idle' | 'busy' | 'installed' | 'other' | 'ready';

export type InstallTarget = { gameVersion: string; loader: string | null; projectType: ProjectType };

export function targetLoaders(loader: string | null): string[] {
	if (!loader) return [];
	return loader === 'quilt' ? ['quilt', 'fabric'] : [loader];
}

export function fitsTarget(v: { gameVersions: string[]; loaders: string[] }, target: InstallTarget): boolean {
	if (!v.gameVersions.includes(target.gameVersion)) return false;
	if (target.projectType !== 'mod') return true;
	const ok = targetLoaders(target.loader);
	return v.loaders.some((l) => ok.includes(l));
}

export type InstalledProject = { projectId: string; versionId: string; matchesInstance: boolean };

export const SORTS: readonly { id: string; label: string }[] = [
	{ id: 'relevance', label: 'sorts.relevance' },
	{ id: 'downloads', label: 'sorts.downloads' },
	{ id: 'follows', label: 'sorts.follows' },
	{ id: 'newest', label: 'sorts.newest' },
	{ id: 'updated', label: 'sorts.updated' }
];

const compactCache = new Map<string, Intl.NumberFormat>();

export function formatCount(n: number): string {
	const tag = intlTag();
	let f = compactCache.get(tag);
	if (!f) {
		f = new Intl.NumberFormat(tag, { notation: 'compact', maximumFractionDigits: 1 });
		compactCache.set(tag, f);
	}
	return f.format(n);
}

export function relativeTime(iso: string, now = Date.now()): string {
	const at = Date.parse(iso);
	if (Number.isNaN(at)) return '';
	const days = Math.floor((now - at) / 86_400_000);
	if (days < 1) return t('time.today');
	if (days === 1) return t('time.yesterday');
	if (days < 30) return t('time.daysAgo', { n: days });
	const months = Math.floor(days / 30);
	if (months < 12) return t('time.monthsAgo', { n: months });
	return t('time.yearsAgo', { n: Math.floor(months / 12) });
}

export type Environment = '' | 'client' | 'server';

export type CatalogFilters = {
	categories: ReadonlySet<string>;
	excludeCategories: ReadonlySet<string>;
	versions: ReadonlySet<string>;
	loaders: ReadonlySet<string>;
	excludeLoaders: ReadonlySet<string>;
	environment: Environment;
	openSource: boolean;
	exclusions: ReadonlySet<string>;
};

export type GameVersionTag = { version: string; release: boolean };

export const EMPTY_FILTERS: CatalogFilters = {
	categories: new Set(),
	excludeCategories: new Set(),
	versions: new Set(),
	loaders: new Set(),
	excludeLoaders: new Set(),
	environment: '',
	openSource: false,
	exclusions: new Set()
};

export const TYPE_LOADERS: Record<ProjectType, readonly string[]> = {
	mod: ['fabric', 'forge', 'neoforge', 'quilt'],
	modpack: ['fabric', 'forge', 'neoforge', 'quilt'],
	shader: ['iris', 'optifine', 'canvas'],
	resourcepack: [],
	datapack: []
};

export type FilterPick = 'category' | 'version' | 'loader';

export function withPick(f: CatalogFilters, kind: FilterPick, id: string, loaders: readonly string[]): CatalogFilters {
	const add = (s: ReadonlySet<string>) => new Set([...s, id]);
	if (kind === 'version') return { ...f, versions: add(f.versions) };
	if (kind === 'loader' || loaders.includes(id)) return { ...f, loaders: add(f.loaders) };
	return { ...f, categories: add(f.categories) };
}

export function filterCount(f: CatalogFilters): number {
	return (
		f.categories.size +
		f.excludeCategories.size +
		f.versions.size +
		f.loaders.size +
		f.excludeLoaders.size +
		(f.environment ? 1 : 0) +
		(f.openSource ? 1 : 0) +
		f.exclusions.size
	);
}

export type ExclusionItem = { id: string; children?: readonly string[] };

export const EXCLUSIONS: readonly ExclusionItem[] = [
	{ id: 'ai_content', children: ['ai_content_code', 'ai_content_assets', 'ai_content_text'] },
	{ id: 'ai_functionality' },
	{ id: 'advertisements' },
	{ id: 'epilepsy_triggers' },
	{ id: 'system_interactions' },
	{ id: 'telemetry', children: ['telemetry_opt_in', 'telemetry_opt_out', 'telemetry_always_active'] },
	{ id: 'paid_features' },
	{ id: 'archived' }
];

const SOFTWARE_ONLY = new Set(['system_interactions', 'telemetry']);

export function exclusionsFor(type: ProjectType): readonly ExclusionItem[] {
	const software = type === 'mod' || type === 'modpack';
	return EXCLUSIONS.filter((e) => software || !SOFTWARE_ONLY.has(e.id));
}

export function searchFilters(f: CatalogFilters) {
	return {
		categories: [...f.categories],
		excludeCategories: [...f.excludeCategories],
		gameVersions: [...f.versions],
		loaders: [...f.loaders],
		excludeLoaders: [...f.excludeLoaders],
		environment: f.environment || null,
		openSource: f.openSource,
		excludeDisclosures: [...f.exclusions]
	};
}
