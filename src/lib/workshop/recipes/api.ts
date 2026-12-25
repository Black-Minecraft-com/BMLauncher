import { invoke } from '#lib/packages/core-bridge/index.ts';
import { remembered } from '../opening.ts';
import type { Recipe } from './design.ts';

export type Tint = { type: string; value?: number; default?: number };
export type Gui = { rotation?: number[]; translation?: number[]; scale?: number[] } | null;
export type Shift = { translation?: number[]; scale?: number[]; left_rotation?: number[]; right_rotation?: number[] } | null;
export type Part =
	| { kind: 'flat'; layers: string[]; tints: Tint[] }
	| { kind: 'solid'; shape: string; skins: Record<string, string>; tints: Tint[]; gui: Gui; shift: Shift }
	| { kind: 'special'; about: Record<string, unknown> | null; gui: Gui };

export type Face = { texture: string; uv?: number[]; rotation?: number; tintindex?: number };
export type Block = { from: number[]; to: number[]; faces: Partial<Record<string, Face>>; rotation?: { origin: number[]; axis?: string; angle?: number; x?: number; y?: number; z?: number; rescale?: boolean }; shade?: boolean };

export type Thing = { id: string; name: string; parts: Part[]; dye?: number };
export type Raw = Record<string, unknown>;

export type RecipeKit = {
	version: string;
	pack: [number, number];
	folders: { recipe: string; advancement: string };
	things: Thing[];
	shapes: Record<string, Block[]>;
	pictures: Record<string, string>;
	groups: Record<string, string[]>;
	recipes: Record<string, Raw>;
	stations: Record<string, string>;
};

export type Entry = { id: string; recipe: Recipe };
export type Pages = Record<string, string>;
export type WorldRecipes = { book: unknown; open: boolean };
export type World = { folder: string; hasIcon: boolean; modified: number | null; copies: number };

export const recipesApi = {
	versions: () => invoke<{ id: string }[]>('recipes_versions'),
	kit: remembered((version, language) => invoke<RecipeKit>('recipes_kit', { version, language })),
	shelf: () => invoke<unknown>('recipes_shelf'),
	keepShelf: (shelf: Entry[]) => invoke<void>('recipes_shelf_save', { shelf }),
	worlds: (rowId: string) => invoke<World[]>('instance_worlds', { rowId }),
	world: (rowId: string, world: string) => invoke<WorldRecipes>('recipes_world', { rowId, world }),
	put: (rowId: string, world: string, pages: Pages) => invoke<void>('recipes_world_put', { rowId, world, pages }),
	file: (name: string, pages: Pages) => invoke<string>('recipes_file', { name, pages })
};
