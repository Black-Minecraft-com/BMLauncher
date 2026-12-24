import type { Variant } from '../api.ts';
import { SIDE, indexOf, layoutOf, regionAt } from './layout.ts';
import { blankPixels, getPixel, setPixel, type Pixels } from './paint.ts';

export const BLANK_SKIN = [201, 199, 209, 255] as const;

export function fromOld(old: Pixels): Pixels {
	const out = blankPixels();
	out.set(old.subarray(0, SIDE * 32 * 4));
	const layout = layoutOf('classic');
	for (let i = 0; i < layout.mirror.length; i++) {
		const region = regionAt(layout, i);
		if (region?.layer === 'inner' && (region.part === 'leftArm' || region.part === 'leftLeg')) setPixel(out, i, getPixel(out, layout.mirror[i]));
	}
	let solid = true;
	for (let y = 0; y < 16 && solid; y++) for (let x = 32; x < 64; x++) if (out[indexOf(x, y) * 4 + 3] < 128) solid = false;
	if (solid) for (let y = 0; y < 16; y++) for (let x = 32; x < 64; x++) setPixel(out, indexOf(x, y), [0, 0, 0, 0]);
	return out;
}

export function tidy(pixels: Pixels, variant: Variant): Pixels {
	const out = blankPixels();
	const layout = layoutOf(variant);
	for (let i = 0; i < layout.regionOf.length; i++) {
		const region = regionAt(layout, i);
		if (!region) continue;
		const [r, g, b, a] = getPixel(pixels, i);
		setPixel(out, i, region.layer === 'inner' ? [r, g, b, 255] : a ? [r, g, b, a] : [0, 0, 0, 0]);
	}
	return out;
}

export function blankSkin(variant: Variant): Pixels {
	const out = blankPixels();
	const layout = layoutOf(variant);
	for (let i = 0; i < layout.regionOf.length; i++) if (regionAt(layout, i)?.layer === 'inner') setPixel(out, i, [...BLANK_SKIN]);
	return out;
}
