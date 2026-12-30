import { invoke } from '#lib/packages/core-bridge/index.ts';
import type { World } from '../bosses/api.ts';
import { remembered } from '../opening.ts';

export type SongKit = { version: string; data: number | null; pack: [number, number]; folder: 'function' | 'functions' };
export type Pages = Record<string, string>;

export const songsApi = {
	versions: () => invoke<{ id: string }[]>('bosses_versions'),
	kit: remembered((version) => invoke<SongKit>('songs_kit', { version })),
	worlds: (rowId: string) => invoke<World[]>('instance_worlds', { rowId }),
	world: (rowId: string, world: string) => invoke<{ book: unknown; open: boolean }>('songs_world', { rowId, world }),
	put: (rowId: string, world: string, pages: Pages) => invoke<void>('songs_world_put', { rowId, world, pages }),
	file: (name: string, pages: Pages) => invoke<string>('songs_file', { name, pages })
};
