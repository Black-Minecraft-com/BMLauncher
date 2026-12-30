import { invoke } from '#lib/packages/core-bridge/index.ts';
import { remembered } from '../opening.ts';
import type { Boss } from './design.ts';

export type Skin = { name: string; skin: string; over: string | null; eyes: string | null };
export type Loot = { id: string; name: string; icon: string };
export type BossKit = {
	version: string;
	data: number | null;
	pack: [number, number];
	folders: { function: string; loot: string };
	mobs: Record<string, Skin>;
	loot: Loot[];
	altar: Loot | null;
};
export type Entry = { id: string; name: string; boss: Boss };
export type Pages = Record<string, string>;
export type World = { folder: string; hasIcon: boolean; modified: number | null; copies: number };

export const bossesApi = {
	versions: () => invoke<{ id: string }[]>('bosses_versions'),
	kit: remembered((version, language) => invoke<BossKit>('bosses_kit', { version, language })),
	shelf: () => invoke<unknown>('bosses_shelf'),
	keepShelf: (shelf: Entry[]) => invoke<void>('bosses_shelf_save', { shelf }),
	worlds: (rowId: string) => invoke<World[]>('instance_worlds', { rowId }),
	world: (rowId: string, world: string) => invoke<{ book: unknown; open: boolean }>('bosses_world', { rowId, world }),
	put: (rowId: string, world: string, pages: Pages) => invoke<void>('bosses_world_put', { rowId, world, pages }),
	file: (name: string, pages: Pages) => invoke<string>('bosses_file', { name, pages })
};
