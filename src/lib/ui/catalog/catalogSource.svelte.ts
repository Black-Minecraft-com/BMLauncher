export type CatalogSource = 'modrinth' | 'curseforge';

const KEY = 'bm.catalog.source';

function load(): CatalogSource {
	try {
		return localStorage.getItem(KEY) === 'curseforge' ? 'curseforge' : 'modrinth';
	} catch {
		return 'modrinth';
	}
}

export const catalogSource = $state<{ value: CatalogSource }>({ value: load() });

export function setCatalogSource(next: CatalogSource) {
	catalogSource.value = next;
	try {
		localStorage.setItem(KEY, next);
	} catch {
		return;
	}
}

export function isCurseForgeId(id: string): boolean {
	return id.startsWith('cf:');
}
