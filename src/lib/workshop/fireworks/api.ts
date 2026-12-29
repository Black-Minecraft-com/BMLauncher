import { invoke } from '#lib/packages/core-bridge/index.ts';
import { bannersApi, type Format } from '../banners/api.ts';
import { remembered } from '../opening.ts';
import type { Firework } from './design.ts';

export type Thing = { name: string | null; icon: string | null };
export type FireworkKit = { version: string; format: Format; dyes: Record<string, Thing>; things: Record<string, Thing> };
export type SavedFirework = { id: string; name: string; firework: Firework };

export const fireworksApi = {
	versions: bannersApi.versions,
	kit: remembered((version, language) => invoke<FireworkKit>('fireworks_kit', { version, language })),
	shelf: () => invoke<unknown>('fireworks_shelf'),
	keepShelf: (shelf: SavedFirework[]) => invoke<void>('fireworks_shelf_save', { shelf })
};
