import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { remembered } from '../opening.ts';
import type { Design } from './design.ts';

export type Format = 'components' | 'tag' | 'numeric';

export type Dye = { id: string; name: string | null; dye: string | null; banner: string | null };

export type Pattern = {
	id: string;
	needsItem: boolean;
	item: string | null;
	names: Record<string, string>;
	art: string;
	shieldArt: string | null;
};

export type Surface = { body: string; cloth: string };

export type BannerKit = {
	version: string;
	format: Format;
	loom: string | null;
	shieldName: string | null;
	dyes: Dye[];
	patterns: Pattern[];
	banner: Surface;
	shield: Surface | null;
};

export type SavedBanner = { id: string; name: string; design: Design };

export const bannersApi = {
	available: () => isTauriAvailable(),
	versions: () => invoke<{ id: string }[]>('banners_versions'),
	kit: remembered((version, language) => invoke<BannerKit>('banners_kit', { version, language })),
	shelf: () => invoke<unknown>('banners_shelf'),
	keepShelf: (shelf: SavedBanner[]) => invoke<void>('banners_shelf_save', { shelf }),
	picture: (pngBase64: string, name: string) => invoke<string>('banners_picture', { pngBase64, name })
};
