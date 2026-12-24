import { logUi } from './uiLog';
import { setCatalogSource, type CatalogSource } from './catalog/catalogSource.svelte.ts';

export type StartPageId = 'home' | 'instances' | 'catalog' | 'servers';
export type StartCatalogType = 'mod' | 'modpack' | 'resourcepack' | 'shader' | 'datapack';

export type StartPage = {
	id: StartPageId;
	tab: string;
	source: CatalogSource;
	type: StartCatalogType;
};

const KEY = 'bm.startPage';
const IDS: readonly StartPageId[] = ['home', 'instances', 'catalog', 'servers'];
const SOURCES: readonly CatalogSource[] = ['modrinth', 'curseforge'];
const TYPES: readonly StartCatalogType[] = ['mod', 'modpack', 'resourcepack', 'shader', 'datapack'];
const DEFAULT: StartPage = { id: 'home', tab: 'all', source: 'modrinth', type: 'mod' };

function valid(raw: unknown): StartPage {
	const r = (raw && typeof raw === 'object' ? raw : {}) as Partial<StartPage>;
	const tab = typeof r.tab === 'string' && r.tab.length <= 128 ? r.tab : DEFAULT.tab;
	return {
		id: IDS.includes(r.id as StartPageId) ? (r.id as StartPageId) : DEFAULT.id,
		tab: tab === 'all' || tab === 'favorites' || tab.startsWith('cat:') ? tab : DEFAULT.tab,
		source: SOURCES.includes(r.source as CatalogSource) ? (r.source as CatalogSource) : DEFAULT.source,
		type: TYPES.includes(r.type as StartCatalogType) ? (r.type as StartCatalogType) : DEFAULT.type
	};
}

function read(): StartPage {
	try {
		return valid(JSON.parse(localStorage.getItem(KEY) ?? 'null'));
	} catch {
		return { ...DEFAULT };
	}
}

export const startPage = $state<{ value: StartPage }>({ value: read() });

export function setStartPage(patch: Partial<StartPage>) {
	const next = valid({ ...startPage.value, ...patch });
	startPage.value = next;
	try {
		if (JSON.stringify(next) === JSON.stringify(DEFAULT)) localStorage.removeItem(KEY);
		else localStorage.setItem(KEY, JSON.stringify(next));
	} catch {
		void 0;
	}
	logUi(`Стартовая страница: ${next.id}${next.id === 'instances' ? ` (${next.tab})` : ''}${next.id === 'catalog' ? ` (${next.source}, ${next.type})` : ''}`);
}

export function startPath(page: StartPage = startPage.value): string {
	if (page.id === 'instances') return page.tab === 'all' ? '/instances' : `/instances?filter=${encodeURIComponent(page.tab)}`;
	if (page.id === 'catalog') return `/mods?type=${page.type}`;
	if (page.id === 'servers') return '/servers';
	return '/';
}

let redirected = false;

export function startRedirectTarget(): string | null {
	if (redirected) return null;
	redirected = true;
	const page = startPage.value;
	if (page.id === 'home') return null;
	if (page.id === 'catalog') setCatalogSource(page.source);
	return startPath(page);
}
