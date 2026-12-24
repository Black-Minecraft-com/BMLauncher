import type { ProjectType } from '../types.ts';

export type Target = { gameVersion: string; loader: string | null };

export type ScreenOptions = {
	readonly startType: ProjectType | null;
	readonly startRow: string | null;
	readonly pinned: boolean;
};

export const START_TYPES: readonly ProjectType[] = ['mod', 'modpack', 'resourcepack', 'shader', 'datapack'];
