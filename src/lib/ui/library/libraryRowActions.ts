import type { InstanceCategoryDto, InstanceListRowDto } from '#lib/packages/instances/index.ts';

export type LibraryRowActions = {
	open: (row: InstanceListRowDto) => void;
	play: (row: InstanceListRowDto) => void;
	toggleFavorite: (row: InstanceListRowDto) => void;
	openFolder: (row: InstanceListRowDto) => void;
	copy: (row: InstanceListRowDto) => void;
	shortcut: (row: InstanceListRowDto) => void;
	rename: (row: InstanceListRowDto) => void;
	toggleCategory: (cat: InstanceCategoryDto, row: InstanceListRowDto) => void;
	newCategory: (row: InstanceListRowDto) => void;
	remove: (row: InstanceListRowDto) => void;
};
