import type { Variant } from '../api.ts';

export const SIDE = 64;
export const CELLS = SIDE * SIDE;

export type PartName = 'head' | 'body' | 'rightArm' | 'leftArm' | 'rightLeg' | 'leftLeg';
export type Layer = 'inner' | 'outer';
export type Face = 'right' | 'front' | 'left' | 'back' | 'top' | 'bottom';
export type Region = { id: number; part: PartName; layer: Layer; face: Face; u: number; v: number; w: number; h: number };
export type Layout = { regions: readonly Region[]; regionOf: Int8Array; mirror: Int16Array; near: readonly (readonly number[])[] };

type Box = { part: PartName; layer: Layer; u: number; v: number; w: number; h: number; d: number };

export const PARTS: readonly PartName[] = ['head', 'body', 'rightArm', 'leftArm', 'rightLeg', 'leftLeg'];

const TWIN: Record<PartName, PartName> = { head: 'head', body: 'body', rightArm: 'leftArm', leftArm: 'rightArm', rightLeg: 'leftLeg', leftLeg: 'rightLeg' };
const TWIN_FACE: Record<Face, Face> = { right: 'left', left: 'right', front: 'front', back: 'back', top: 'top', bottom: 'bottom' };

const CORNERS: Record<PartName, Record<Layer, [number, number]>> = {
	head: { inner: [0, 0], outer: [32, 0] },
	body: { inner: [16, 16], outer: [16, 32] },
	rightArm: { inner: [40, 16], outer: [40, 32] },
	leftArm: { inner: [32, 48], outer: [48, 48] },
	rightLeg: { inner: [0, 16], outer: [0, 32] },
	leftLeg: { inner: [16, 48], outer: [0, 48] }
};

export function sizeOf(part: PartName, variant: Variant): { w: number; h: number; d: number } {
	if (part === 'head') return { w: 8, h: 8, d: 8 };
	if (part === 'body') return { w: 8, h: 12, d: 4 };
	const arm = part === 'rightArm' || part === 'leftArm';
	return { w: arm && variant === 'slim' ? 3 : 4, h: 12, d: 4 };
}

function facesOf({ part, layer, u, v, w, h, d }: Box): Omit<Region, 'id'>[] {
	const at = (face: Face, x: number, y: number, fw: number, fh: number) => ({ part, layer, face, u: x, v: y, w: fw, h: fh });
	return [
		at('right', u, v + d, d, h),
		at('front', u + d, v + d, w, h),
		at('left', u + d + w, v + d, d, h),
		at('back', u + d * 2 + w, v + d, w, h),
		at('top', u + d, v, w, d),
		at('bottom', u + d + w, v, w, d)
	];
}

export function cubeAt(face: Face, s: number, t: number, w: number, h: number, d: number): [number, number, number] {
	if (face === 'right') return [0, t, s];
	if (face === 'left') return [w - 1, t, d - 1 - s];
	if (face === 'front') return [s, t, d - 1];
	if (face === 'back') return [w - 1 - s, t, 0];
	return face === 'top' ? [s, 0, t] : [s, h - 1, t];
}

export const indexOf = (x: number, y: number) => y * SIDE + x;
export const xOf = (index: number) => index % SIDE;
export const yOf = (index: number) => Math.floor(index / SIDE);

function build(variant: Variant): Layout {
	const regions: Region[] = [];
	for (const part of PARTS) {
		for (const layer of ['inner', 'outer'] as const) {
			const [u, v] = CORNERS[part][layer];
			for (const face of facesOf({ part, layer, u, v, ...sizeOf(part, variant) })) regions.push({ id: regions.length, ...face });
		}
	}
	const regionOf = new Int8Array(CELLS).fill(-1);
	const mirror = new Int16Array(CELLS).fill(-1);
	const near: number[][] = Array.from({ length: CELLS }, () => []);
	const cubes = new Map<string, number[]>();
	for (const r of regions) {
		const twin = regions.find((o) => o.part === TWIN[r.part] && o.layer === r.layer && o.face === TWIN_FACE[r.face])!;
		const { w, h, d } = sizeOf(r.part, variant);
		for (let t = 0; t < r.h; t++) {
			for (let s = 0; s < r.w; s++) {
				const i = indexOf(r.u + s, r.v + t);
				regionOf[i] = r.id;
				mirror[i] = indexOf(twin.u + r.w - 1 - s, twin.v + t);
				if (s > 0) near[i].push(i - 1);
				if (s < r.w - 1) near[i].push(i + 1);
				if (t > 0) near[i].push(i - SIDE);
				if (t < r.h - 1) near[i].push(i + SIDE);
				const key = `${r.part}.${r.layer}.${cubeAt(r.face, s, t, w, h, d).join('.')}`;
				const cube = cubes.get(key);
				if (cube) cube.push(i);
				else cubes.set(key, [i]);
			}
		}
	}
	for (const cube of cubes.values()) for (const a of cube) for (const b of cube) if (a !== b) near[a].push(b);
	return { regions, regionOf, mirror, near };
}

const ready: Partial<Record<Variant, Layout>> = {};

export function layoutOf(variant: Variant): Layout {
	return (ready[variant] ??= build(variant));
}

export function regionAt(layout: Layout, index: number): Region | null {
	const id = layout.regionOf[index] ?? -1;
	return id < 0 ? null : layout.regions[id];
}

export function beneath(layout: Layout, index: number): number | null {
	const region = regionAt(layout, index);
	if (region?.layer !== 'outer') return null;
	const under = findRegion(layout, region.part, 'inner', region.face);
	return index + (under.v - region.v) * SIDE + under.u - region.u;
}

export function findRegion(layout: Layout, part: PartName, layer: Layer, face: Face): Region {
	return layout.regions.find((r) => r.part === part && r.layer === layer && r.face === face)!;
}
