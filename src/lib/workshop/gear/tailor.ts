import { Matrix4, type BufferGeometry } from 'three';
import { boxQuads, type Box, type Quad } from '../recipes/shape.ts';
import type { GearKit, Layer, TrimMaterial, TrimPattern } from './api.ts';
import { suitOf, type Piece, type Slot } from './design.ts';

export type Limb = 'head' | 'body' | 'rightArm' | 'leftArm' | 'rightLeg' | 'leftLeg';
export type Shell = { limb: Limb; boxes: Box[]; mirrored?: boolean };

const SHEET = { width: 64, height: 32 };
const HEAD: Box = { at: [-4, -8, -4], size: [8, 8, 8], uv: [0, 0] };
const BODY: Box = { at: [-4, 0, -2], size: [8, 12, 4], uv: [16, 16] };
const RIGHT_ARM: Box = { at: [-3, -2, -2], size: [4, 12, 4], uv: [40, 16] };
const LEG: Box = { at: [-2, 0, -2], size: [4, 12, 4], uv: [0, 16] };
const grown = (box: Box, grow: number): Box => ({ ...box, grow });
const legs = (grow: number): Shell[] => [
	{ limb: 'rightLeg', boxes: [grown(LEG, grow)] },
	{ limb: 'leftLeg', boxes: [grown(LEG, grow)], mirrored: true }
];

const SHELLS: Record<'head' | 'chest' | 'legs' | 'feet', Shell[]> = {
	head: [{ limb: 'head', boxes: [grown(HEAD, 1), { ...HEAD, uv: [32, 0], grow: 1.5 }] }],
	chest: [
		{ limb: 'body', boxes: [grown(BODY, 1.01)] },
		{ limb: 'rightArm', boxes: [grown(RIGHT_ARM, 1)] },
		{ limb: 'leftArm', boxes: [grown(RIGHT_ARM, 1)], mirrored: true }
	],
	legs: [{ limb: 'body', boxes: [grown(BODY, 0.51)] }, ...legs(0.4)],
	feet: legs(0.9)
};

export const shellsOf = (slot: Slot): Shell[] => (slot === 'hand' || slot === 'off' ? [] : SHELLS[slot]);

export function shellQuads({ boxes, mirrored }: Shell): Quad[] {
	return boxQuads(boxes, SHEET, new Matrix4().makeScale(mirrored ? -1 : 1, -1, -1));
}

const INSET = 0.14;

export function snug<G extends BufferGeometry>(geometry: G, width: number, height: number): G {
	const uv = geometry.getAttribute('uv');
	const step = geometry.index ? 4 : 6;
	for (let from = 0; from < uv.count; from += step) {
		const spots = Array.from({ length: step }, (_, i) => [uv.getX(from + i), uv.getY(from + i)]);
		const [us, vs] = [0, 1].map((axis) => spots.map((s) => s[axis]));
		const middle = [(Math.min(...us) + Math.max(...us)) / 2, (Math.min(...vs) + Math.max(...vs)) / 2];
		for (const [i, [u, v]] of spots.entries()) uv.setXY(from + i, u + (Math.sign(middle[0] - u) * INSET) / width, v + (Math.sign(middle[1] - v) * INSET) / height);
	}
	uv.needsUpdate = true;
	return geometry;
}

type Load = (name: string) => Promise<HTMLCanvasElement | null>;

function sheet(width: number, height: number): [HTMLCanvasElement, CanvasRenderingContext2D] {
	const canvas = document.createElement('canvas');
	canvas.width = width;
	canvas.height = height;
	const pen = canvas.getContext('2d', { willReadFrequently: true })!;
	pen.imageSmoothingEnabled = false;
	return [canvas, pen];
}

export function washed(skin: HTMLCanvasElement, color: string): HTMLCanvasElement {
	const [canvas, pen] = sheet(skin.width, skin.height);
	pen.drawImage(skin, 0, 0);
	pen.globalCompositeOperation = 'multiply';
	pen.fillStyle = color;
	pen.fillRect(0, 0, skin.width, skin.height);
	pen.globalCompositeOperation = 'destination-in';
	pen.drawImage(skin, 0, 0);
	return canvas;
}

const pixels = (canvas: HTMLCanvasElement): Uint8ClampedArray => canvas.getContext('2d', { willReadFrequently: true })!.getImageData(0, 0, canvas.width, canvas.height).data;

export function repainted(source: Uint8ClampedArray, from: Uint8ClampedArray, to: Uint8ClampedArray): Uint8ClampedArray<ArrayBuffer> {
	const swap = new Map<number, number>();
	const key = (data: Uint8ClampedArray, i: number) => (data[i] << 16) | (data[i + 1] << 8) | data[i + 2];
	for (let i = 0; i < Math.min(from.length, to.length); i += 4) if (from[i + 3]) swap.set(key(from, i), i);
	const out = new Uint8ClampedArray(source);
	for (let i = 0; i < out.length; i += 4) {
		if (!out[i + 3]) continue;
		const at = swap.get(key(out, i));
		if (at === undefined) continue;
		out[i] = to[at];
		out[i + 1] = to[at + 1];
		out[i + 2] = to[at + 2];
		out[i + 3] = Math.round((out[i + 3] * to[at + 3]) / 255);
	}
	return out;
}

export const LEATHER = '#a06540';

export async function trimSkin(load: Load, base: string | null, pattern: TrimPattern, material: TrimMaterial, asset: string | null, inner: boolean): Promise<HTMLCanvasElement | null> {
	const palette = material.darker && asset === material.id ? material.darker : material.palette;
	const [art, from, to] = await Promise.all([load(inner ? pattern.inner : pattern.outer), base ? load(base) : null, load(palette)]);
	if (!art) return null;
	if (!from || !to) return art;
	const [canvas, pen] = sheet(art.width, art.height);
	pen.putImageData(new ImageData(repainted(pixels(art), pixels(from), pixels(to)), art.width, art.height), 0, 0);
	return canvas;
}

export async function coatOf(kit: GearKit, load: Load, slot: Slot, piece: Piece): Promise<HTMLCanvasElement | null> {
	const asset = suitOf(piece.id);
	const inner = slot === 'legs';
	const layers: Layer[] = (asset && kit.suits[asset]?.[inner ? 'inner' : 'outer']) || [];
	const skins = await Promise.all(layers.map(({ skin }) => load(skin)));
	const [first] = skins;
	if (!first) return null;
	const pattern = kit.trims.patterns.find((p) => p.id === piece.trim?.pattern);
	const material = kit.trims.materials.find((m) => m.id === piece.trim?.material);
	const trim = pattern && material ? await trimSkin(load, kit.trims.base, pattern, material, asset, inner) : null;
	const [canvas, pen] = sheet(Math.max(first.width, trim?.width ?? 0), Math.max(first.height, trim?.height ?? 0));
	for (const [i, skin] of skins.entries()) if (skin) pen.drawImage(layers[i].dyed ? washed(skin, piece.dye ?? LEATHER) : skin, 0, 0, canvas.width, canvas.height);
	if (trim) pen.drawImage(trim, 0, 0, canvas.width, canvas.height);
	return canvas;
}
