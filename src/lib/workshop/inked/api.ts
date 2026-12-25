import { invoke } from '#lib/packages/core-bridge/index.ts';
import { remembered } from '../opening.ts';
import type { Format } from '../banners/api.ts';
import type { Inked } from './ink.ts';

export type Sheet = { art: string; height: number; ascent: number; rows: string[] };

export type Rare = {
	hex: Record<string, { bits: string; span: [number, number] | null }>;
	pages: Record<string, string>;
	sizes: Record<string, number>;
};

export type NamedItem = { id: string; name: string; art: string };

export type TextKit = {
	version: string;
	format: Format;
	data: number | null;
	sign: string;
	sheets: Sheet[];
	items: NamedItem[];
};

export type SavedText = { id: string; design: Inked };

export const inkedApi = {
	versions: () => invoke<{ id: string }[]>('banners_versions'),
	kit: remembered((version, language) => invoke<TextKit>('inked_kit', { version, language })),
	rare: (version: string, letters: string) => invoke<Rare>('inked_rare', { version, letters }),
	shelf: () => invoke<unknown>('inked_shelf'),
	keepShelf: (shelf: SavedText[]) => invoke<void>('inked_shelf_save', { shelf })
};
