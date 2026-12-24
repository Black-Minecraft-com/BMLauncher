export type ExportTarget = 'mrpack' | 'server';
export type ServerFormat = 'zip' | 'folder';

export type ExportNode = {
	path: string;
	name: string;
	isDir: boolean;
	size: number;
	defaultOn: boolean;
	children: ExportNode[];
};

export type ExportSettings = {
	name: string;
	version: string;
	selected: string[] | null;
	target: ExportTarget;
	serverFormat: ServerFormat;
	includeIcon: boolean | null;
	serverCore: boolean | null;
};

export type ExportOverview = {
	label: string;
	iconUrl: string | null;
	minecraft: string;
	loader: string | null;
	loaderVersion: string | null;
	tree: ExportNode[];
	saved: ExportSettings | null;
};

export type ExportOutcome = {
	path: string;
	fileName: string;
	target: ExportTarget;
	linked: number;
	embedded: number;
	skipped: number;
	mods: number;
	clientOnly: number;
	offline: boolean;
	minecraft: string;
	loader: string | null;
	loaderVersion: string | null;
	core: boolean;
	java: number | null;
};

export type CheckState = 'on' | 'off' | 'partial';

export const LOADER_NAMES: Record<string, string> = {
	fabric: 'Fabric',
	quilt: 'Quilt',
	forge: 'Forge',
	neoforge: 'NeoForge'
};

export function formatSize(n: number): string {
	if (n < 1024) return `${n} B`;
	if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
	if (n < 1024 * 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`;
	return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}
