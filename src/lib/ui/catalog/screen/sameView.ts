import type { ProjectType } from '../types.ts';

export const sameView = (saved: ProjectType, asked: ProjectType | null): boolean => !asked || asked === saved;
