export type Rgb = readonly [number, number, number];

export const DYES: readonly { id: string; hex: string }[] = [
	{ id: 'white', hex: 'f9fffe' },
	{ id: 'orange', hex: 'f9801d' },
	{ id: 'magenta', hex: 'c74ebd' },
	{ id: 'light_blue', hex: '3ab3da' },
	{ id: 'yellow', hex: 'fed83d' },
	{ id: 'lime', hex: '80c71f' },
	{ id: 'pink', hex: 'f38baa' },
	{ id: 'gray', hex: '474f52' },
	{ id: 'light_gray', hex: '9d9d97' },
	{ id: 'cyan', hex: '169c9c' },
	{ id: 'purple', hex: '8932b8' },
	{ id: 'blue', hex: '3c44aa' },
	{ id: 'brown', hex: '835432' },
	{ id: 'green', hex: '5e7c16' },
	{ id: 'red', hex: 'b02e26' },
	{ id: 'black', hex: '1d1d21' }
];

const SHELF_ORDER = ['white', 'light_gray', 'gray', 'black', 'brown', 'red', 'orange', 'yellow', 'lime', 'green', 'cyan', 'light_blue', 'blue', 'purple', 'magenta', 'pink'];

export function dyeNumber(id: string): number {
	return DYES.findIndex((d) => d.id === id);
}

export function dyeRgb(id: string): Rgb {
	const hex = DYES.find((d) => d.id === id)?.hex ?? 'ffffff';
	return [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16)) as unknown as Rgb;
}

export function dyeLight(id: string): number {
	const [r, g, b] = dyeRgb(id);
	return r * 0.3 + g * 0.59 + b * 0.11;
}

export function paperFor(ink: string, wanted: string): string {
	const light = dyeLight(ink);
	if (wanted !== ink && Math.abs(dyeLight(wanted) - light) > 60) return wanted;
	return light > 130 ? 'black' : 'white';
}

export function dyeCss(id: string): string {
	return `rgb(${dyeRgb(id).join(' ')})`;
}

export function onShelf(ids: readonly string[]): string[] {
	const known = SHELF_ORDER.filter((id) => ids.includes(id));
	return [...known, ...ids.filter((id) => dyeNumber(id) >= 0 && !known.includes(id))];
}
