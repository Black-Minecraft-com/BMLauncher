import { dyeNumber } from './dyes.ts';
import { byCode } from './codes.ts';

export type Layer = { pattern: string; color: string };
export type Design = { base: string; layers: Layer[] };

export const LOOM_LAYERS = 6;
export const MOST_LAYERS = 16;

export function recipe(base: string, layers: string): Design {
	return {
		base,
		layers: layers
			.split(' ')
			.filter(Boolean)
			.map((part) => {
				const [code, color] = part.split(':');
				return { pattern: byCode(code), color };
			})
	};
}

export function moved<T>(list: readonly T[], from: number, to: number): T[] {
	const next = [...list];
	const [x] = next.splice(from, 1);
	next.splice(to, 0, x);
	return next;
}

export function sameDesign(a: Design, b: Design): boolean {
	return (
		a.base === b.base &&
		a.layers.length === b.layers.length &&
		a.layers.every((l, i) => l.pattern === b.layers[i].pattern && l.color === b.layers[i].color)
	);
}

export function readDesign(raw: unknown): Design | null {
	const value = raw as Partial<Design> | null;
	if (!value || typeof value !== 'object' || typeof value.base !== 'string' || dyeNumber(value.base) < 0 || !Array.isArray(value.layers)) return null;
	const layers = value.layers.filter(
		(l): l is Layer => !!l && typeof l.pattern === 'string' && /^[a-z0-9_]+$/.test(l.pattern) && typeof l.color === 'string' && dyeNumber(l.color) >= 0
	);
	return { base: value.base, layers: layers.slice(0, MOST_LAYERS).map(({ pattern, color }) => ({ pattern, color })) };
}

export function strangers(design: Design, known: readonly { id: string }[]): string[] {
	return [...new Set(design.layers.map((l) => l.pattern))].filter((id) => !known.some((k) => k.id === id));
}
