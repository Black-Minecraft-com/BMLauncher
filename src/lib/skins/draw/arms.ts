import type { Variant } from '../api.ts';
import { findRegion, indexOf, layoutOf, type Face, type Layer, type PartName } from './layout.ts';
import { blankPixels, getPixel, setPixel, type Pixels } from './paint.ts';

export type Shape = { pixels: Pixels; variant: Variant; spare: Pixels | null };

type Pair = { slim: number; wide: number };
type Lost = { wide: number; beside: Pair };

const FACES: readonly Face[] = ['right', 'front', 'left', 'back', 'top', 'bottom'];

function columns(part: PartName, face: Face): { shift: number; lost: number; beside: number } | null {
	if (face === 'right' || face === 'left') return null;
	const head = (part === 'leftArm') !== (face === 'back');
	return head ? { shift: 1, lost: 0, beside: 1 } : { shift: 0, lost: 3, beside: 2 };
}

function match(): { pairs: Pair[]; lost: Lost[] } {
	const slim = layoutOf('slim');
	const wide = layoutOf('classic');
	const pairs: Pair[] = [];
	const lost: Lost[] = [];
	for (const part of ['rightArm', 'leftArm'] as const) {
		for (const layer of ['inner', 'outer'] as Layer[]) {
			for (const face of FACES) {
				const a = findRegion(slim, part, layer, face);
				const b = findRegion(wide, part, layer, face);
				const cut = columns(part, face);
				for (let t = 0; t < a.h; t++) {
					for (let s = 0; s < a.w; s++) pairs.push({ slim: indexOf(a.u + s, a.v + t), wide: indexOf(b.u + s + (cut?.shift ?? 0), b.v + t) });
					if (cut) lost.push({ wide: indexOf(b.u + cut.lost, b.v + t), beside: { wide: indexOf(b.u + cut.beside, b.v + t), slim: indexOf(a.u + cut.beside - cut.shift, a.v + t) } });
				}
			}
		}
	}
	return { pairs, lost };
}

let known: ReturnType<typeof match> | null = null;

const alike = (a: readonly number[], b: readonly number[]) => a.every((x, i) => x === b[i]);

function withoutArms(pixels: Pixels, variant: Variant): Pixels {
	const out = blankPixels();
	out.set(pixels);
	const { regions, regionOf } = layoutOf(variant);
	for (let i = 0; i < regionOf.length; i++) {
		const part = regionOf[i] < 0 ? null : regions[regionOf[i]].part;
		if (part === 'rightArm' || part === 'leftArm') setPixel(out, i, [0, 0, 0, 0]);
	}
	return out;
}

export function reshape(shape: Shape, to: Variant): Shape {
	if (shape.variant === to) return shape;
	const { pairs, lost } = (known ??= match());
	const { pixels, spare } = shape;
	const out = withoutArms(pixels, shape.variant);
	if (to === 'slim') {
		for (const p of pairs) setPixel(out, p.slim, getPixel(pixels, p.wide));
		return { pixels: out, variant: to, spare: pixels.slice() };
	}
	for (const p of pairs) setPixel(out, p.wide, getPixel(pixels, p.slim));
	for (const { wide, beside } of lost) {
		const now = getPixel(pixels, beside.slim);
		const kept = spare && alike(getPixel(spare, beside.wide), now);
		setPixel(out, wide, kept ? getPixel(spare, wide) : now);
	}
	return { pixels: out, variant: to, spare: null };
}
