const NAME = /^\d+\.(png|jpg|webp|gif)$/;
export const MIN_DIM = 15;
export const MAX_DIM = 95;
export const USUAL_DIM = 55;
export const TURN_MINUTES = ['1', '5', '15', '60'] as const;
export type TurnMinutes = (typeof TURN_MINUTES)[number];

export type Saved = { file: string | null; dim: number; turning: boolean; minutes: TurnMinutes; flipped: string[] };

export function readSaved(raw: string | null): Saved {
	let saved: Partial<Saved> | null = null;
	try {
		saved = JSON.parse(raw ?? 'null') as Partial<Saved> | null;
	} catch {
		saved = null;
	}
	return {
		file: typeof saved?.file === 'string' && NAME.test(saved.file) ? saved.file : null,
		dim: Math.min(MAX_DIM, Math.max(MIN_DIM, Number(saved?.dim) || USUAL_DIM)),
		turning: saved?.turning === true,
		minutes: TURN_MINUTES.find((m) => m === saved?.minutes) ?? '5',
		flipped: Array.isArray(saved?.flipped) ? saved.flipped.filter((name) => typeof name === 'string' && NAME.test(name)) : []
	};
}

export function nextFile(files: readonly string[], now: string | null): string | null {
	if (files.length === 0) return null;
	return files[(files.indexOf(now ?? '') + 1) % files.length];
}
