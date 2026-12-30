import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import type { Cape } from './design.ts';

export const ELY_SKINS: boolean = import.meta.env.DEV;

export type SavedCape = { id: string; name: string; cape: Cape };

export const capesApi = {
	available: () => isTauriAvailable(),
	shelf: () => invoke<unknown>('capes_shelf'),
	optifine: (nick: string) => invoke<string | null>('capes_optifine', { nick }),
	keepShelf: (shelf: SavedCape[]) => invoke<void>('capes_shelf_save', { shelf })
};
