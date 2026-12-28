import type { ProjectType } from '../types.ts';

export const CATALOG_TABS: readonly { id: ProjectType; label: string }[] = [
	{ id: 'mod', label: 'nav.mods' },
	{ id: 'modpack', label: 'nav.modpacks' },
	{ id: 'resourcepack', label: 'nav.resourcepacks' },
	{ id: 'shader', label: 'nav.shaders' },
	{ id: 'datapack', label: 'nav.datapacks' }
];
