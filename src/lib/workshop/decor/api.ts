import { invoke } from '#lib/packages/core-bridge/index.ts';
import { remembered } from '../opening.ts';

export type Painting = { id: string; name: string; wide: number; high: number; art: string };
export type DecorKit = { version: string; totem: string | null; totemName: string | null; paintings: Painting[]; room: Record<string, string> };
export type Sheets = Record<string, string>;

export const decorApi = {
	versions: () => invoke<{ id: string }[]>('decor_versions'),
	kit: remembered((version, language) => invoke<DecorKit>('decor_kit', { version, language })),
	shelf: () => invoke<unknown>('decor_shelf'),
	keepShelf: (shelf: unknown[]) => invoke<void>('decor_shelf_save', { shelf }),
	inside: (rowId: string) => invoke<boolean>('decor_inside', { rowId }),
	put: (rowId: string, sheets: Sheets) => invoke<void>('decor_put', { rowId, sheets }),
	file: (version: string, name: string, sheets: Sheets) => invoke<string>('decor_file', { version, name, sheets })
};
