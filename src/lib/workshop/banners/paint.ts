import type { Design } from './design.ts';
import { dyeRgb, type Rgb } from './dyes.ts';

export const SHEET = 64;
export const FLAG = { u: 1, v: 1, w: 20, h: 40 };
export const PLATE = { u: 1, v: 1, w: 12, h: 22 };

export type Pixels = Uint8ClampedArray<ArrayBuffer>;
export type Cloth = { body: Pixels; cloth: Pixels; art: Map<string, Pixels> };

export function hasSoftEdges(art: Pixels): boolean {
	for (let i = 3; i < art.length; i += 4) if (art[i] > 0 && art[i] < 255) return true;
	return false;
}

export function fromOldMask(mask: Pixels, body: Pixels): Pixels {
	const out = new Uint8ClampedArray(mask.length);
	for (let i = 0; i < mask.length; i += 4) {
		if (!mask[i + 3]) continue;
		out[i] = body[i];
		out[i + 1] = body[i + 1];
		out[i + 2] = body[i + 2];
		out[i + 3] = mask[i];
	}
	return out;
}

function lay(out: Pixels, art: Pixels, [r, g, b]: Rgb) {
	const tint = [r / 255, g / 255, b / 255];
	for (let i = 0; i < out.length; i += 4) {
		const top = art[i + 3] / 255;
		if (!top) continue;
		const under = (out[i + 3] / 255) * (1 - top);
		const alpha = top + under;
		for (let c = 0; c < 3; c++) out[i + c] = (art[i + c] * tint[c] * top + out[i + c] * under) / alpha;
		out[i + 3] = alpha * 255;
	}
}

export function compose(cloth: Cloth, design: Design): Pixels {
	const out = new Uint8ClampedArray(cloth.body);
	lay(out, cloth.cloth, dyeRgb(design.base));
	for (const { pattern, color } of design.layers) {
		const art = cloth.art.get(pattern);
		if (art) lay(out, art, dyeRgb(color));
	}
	return out;
}
