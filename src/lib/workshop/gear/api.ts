import { invoke } from '#lib/packages/core-bridge/index.ts';
import { remembered } from '../opening.ts';
import type { Format } from '../banners/api.ts';
import type { Block, Gui, Part } from '../recipes/api.ts';
import type { Kit } from './design.ts';

export type Place = 'head' | 'chest' | 'legs' | 'feet' | 'hand';
export type GearThing = { id: string; name: string; slot: Place; parts: Part[]; held: { parts: Part[]; right: Gui; left: Gui } | null };

export type Charm = {
	id: string;
	number: number | null;
	name: string;
	most: number;
	weight: number;
	fits: string[];
	rivals: string[];
	treasure: boolean;
	curse: boolean;
};

export type Layer = { skin: string; dyed: boolean };
export type Suit = { outer: Layer[]; inner: Layer[] };
export type TrimPattern = { id: string; name: string; item: string | null; outer: string; inner: string };
export type TrimMaterial = { id: string; name: string; item: string | null; color: string | null; palette: string; darker: string | null };

export type GearKit = {
	version: string;
	format: Format;
	data: number | null;
	things: GearThing[];
	templates: GearThing[];
	charms: Charm[];
	suits: Record<string, Suit>;
	trims: { base: string | null; patterns: TrimPattern[]; materials: TrimMaterial[] };
	wings: string | null;
	shine: { item: string | null; armor: string | null };
	shapes: Record<string, Block[]>;
	pictures: Record<string, string>;
};

export type SavedKit = { id: string; kit: Kit };

export const gearApi = {
	versions: () => invoke<{ id: string }[]>('banners_versions'),
	kit: remembered((version, language) => invoke<GearKit>('gear_kit', { version, language })),
	shelf: () => invoke<unknown>('gear_shelf'),
	keepShelf: (shelf: SavedKit[]) => invoke<void>('gear_shelf_save', { shelf })
};
