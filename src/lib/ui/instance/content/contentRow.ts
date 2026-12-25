import type { ContentItem, ContentKind } from '../contentUpdates.svelte.ts';

export type ContentSortKey = 'name' | 'modified' | 'size';

export type ContentSortDir = 'asc' | 'desc';

export type RawContentFile = {
	file: string;
	name: string;
	enabled: boolean;
	size: number;
	modified: number | null;
	isDir?: boolean;
	title?: string | null;
	version?: string | null;
	authors?: string[];
	icon?: string | null;
};

export type ContentRow = {
	key: string;
	kind: ContentKind;
	file: string;
	path: string;
	name: string;
	authors: string;
	iconUrl: string | null;
	projectId: string | null;
	version: string | null;
	update: string | null;
	enabled: boolean;
	size: number | null;
	modified: number | null;
	isDir: boolean;
	world: string | null;
	frozen: boolean;
	ours: boolean;
	link: string | null;
};

const OURS = /^bm-cosmetics/i;

export function isLauncherMod(file: string): boolean {
	return OURS.test(file);
}

const FOLDERS: Record<ContentKind, string> = {
	mod: 'mods',
	resourcepack: 'resourcepacks',
	shader: 'shaderpacks',
	datapack: 'datapacks'
};

const CF_FOLDERS: Record<string, string> = {
	mod: 'mc-mods',
	resourcepack: 'texture-packs',
	shader: 'shaders',
	datapack: 'data-packs'
};

export class ContentRowBuilder {
	static folder(kind: ContentKind): string {
		return FOLDERS[kind];
	}

	static linkOf(item: ContentItem | undefined): string | null {
		if (!item?.slug || !item.projectType) return null;
		if (item.projectId.startsWith('cf:')) return `https://www.curseforge.com/minecraft/${CF_FOLDERS[item.projectType] ?? 'mc-mods'}/${item.slug}`;
		return `https://modrinth.com/${item.projectType}/${item.slug}`;
	}

	static fromFiles(kind: ContentKind, files: readonly RawContentFile[], items: readonly ContentItem[]): ContentRow[] {
		const byPath = new Map(items.map((i) => [i.path, i]));
		const folder = FOLDERS[kind];
		return files.map((f) => {
			const path = `${folder}/${f.file}`;
			const item = byPath.get(path);
			return {
				key: path,
				kind,
				file: f.file,
				path,
				name: item?.title || f.title || f.name,
				authors: (f.authors ?? []).join(', '),
				iconUrl: item?.iconUrl ?? f.icon ?? null,
				projectId: item?.projectId ?? null,
				version: item?.current.number ?? f.version ?? null,
				update: item?.update?.number ?? null,
				enabled: f.enabled,
				size: f.size,
				modified: f.modified,
				isDir: f.isDir ?? false,
				world: null,
				frozen: item?.frozen ?? false,
				ours: kind === 'mod' && isLauncherMod(f.file),
				link: ContentRowBuilder.linkOf(item)
			};
		});
	}

	static fromDatapacks(items: readonly ContentItem[]): ContentRow[] {
		return items
			.filter((i) => i.kind === 'datapack')
			.map((i) => ({
				key: i.path,
				kind: 'datapack' as const,
				file: i.fileName,
				path: i.path,
				name: i.title || i.fileName,
				authors: '',
				iconUrl: i.iconUrl,
				projectId: i.projectId,
				version: i.current.number,
				update: i.update?.number ?? null,
				enabled: i.enabled,
				size: null,
				modified: null,
				isDir: false,
				world: i.world,
				frozen: i.frozen,
				ours: false,
				link: ContentRowBuilder.linkOf(i)
			}));
	}
}

export class ContentSorter {
	static sort(rows: readonly ContentRow[], key: ContentSortKey, dir: ContentSortDir): ContentRow[] {
		const sign = dir === 'asc' ? 1 : -1;
		const byName = (a: ContentRow, b: ContentRow) => a.name.localeCompare(b.name, undefined, { numeric: true, sensitivity: 'base' });
		const missing = (v: number | null) => v === null;
		return [...rows].sort((a, b) => {
			const first = Number(Boolean(b.update)) - Number(Boolean(a.update));
			if (first) return first;
			const mine = Number(b.ours) - Number(a.ours);
			if (mine) return mine;
			if (key === 'name') return sign * byName(a, b);
			const x = key === 'size' ? a.size : a.modified;
			const y = key === 'size' ? b.size : b.modified;
			if (missing(x) && missing(y)) return byName(a, b);
			if (missing(x)) return 1;
			if (missing(y)) return -1;
			return sign * ((x as number) - (y as number)) || byName(a, b);
		});
	}
}

export type ContentFilters = { updates: boolean; disabled: boolean; query: string };

export class ContentFilter {
	static apply(rows: readonly ContentRow[], filters: ContentFilters): ContentRow[] {
		const q = filters.query.trim().toLowerCase();
		return rows.filter((r) => {
			if (filters.updates && !r.update) return false;
			if (filters.disabled && r.enabled) return false;
			if (q && !r.name.toLowerCase().includes(q) && !r.file.toLowerCase().includes(q)) return false;
			return true;
		});
	}
}
