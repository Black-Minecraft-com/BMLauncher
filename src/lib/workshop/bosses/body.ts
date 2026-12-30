import { Matrix4 } from 'three';
import { boxQuads, type Quad, type Sheet } from '../recipes/shape.ts';
import type { Shell } from '../gear/tailor.ts';
import type { Part } from './shapes.ts';

const PLAIN = new Matrix4();
const ACROSS = new Matrix4().makeScale(-1, 1, 1);
const turned = (quads: Quad[]): Quad[] => quads.map((q) => ({ ...q, at: [...q.at].reverse(), uv: [...q.uv].reverse() }));

export function partQuads(part: Part, sheet: Sheet): Quad[] {
	return (part.boxes ?? []).flatMap(([x, y, z, w, h, d, u, v, grow, mirror]) => {
		const box = { at: [mirror ? -x - w : x, y, z], size: [w, h, d], uv: [u, v], grow } as Parameters<typeof boxQuads>[0][number];
		return mirror ? turned(boxQuads([box], sheet, ACROSS)) : boxQuads([box], sheet, PLAIN);
	});
}

export const coatQuads = ({ boxes, mirrored }: Shell): Quad[] => boxQuads(boxes, { width: 64, height: 32 }, mirrored ? ACROSS : PLAIN);
