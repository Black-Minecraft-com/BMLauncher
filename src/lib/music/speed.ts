export const SLOWEST = 50;
export const USUAL = 100;
export const FASTEST = 150;

export function readSpeed(text: string | null | undefined): number {
	const saved = Number(text ?? USUAL);
	return Number.isInteger(saved) && saved >= SLOWEST && saved <= FASTEST ? saved : USUAL;
}
