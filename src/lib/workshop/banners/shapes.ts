import { BoxGeometry, type BufferAttribute } from 'three';
import { SHEET } from './paint.ts';

type Cut = { u: number; v: number; w: number; h: number; d: number };

export function cutBox({ u, v, w, h, d }: Cut, grid: [number, number] = [1, 1]): BoxGeometry {
	const box = new BoxGeometry(w, h, d, grid[0], grid[1], 1);
	const faces: [number, number, number, number][] = [
		[u + d + w, v + d, d, h],
		[u, v + d, d, h],
		[u + d, v, w, d],
		[u + d + w, v, w, d],
		[u + d, v + d, w, h],
		[u + d * 2 + w, v + d, w, h]
	];
	const uv = box.getAttribute('uv') as BufferAttribute;
	const index = box.getIndex()!;
	for (const [i, group] of box.groups.entries()) {
		const [x, y, wide, high] = faces[i];
		const points = new Set<number>();
		for (let k = group.start; k < group.start + group.count; k++) points.add(index.getX(k));
		for (const p of points) uv.setXY(p, (x + uv.getX(p) * wide) / SHEET, 1 - (y + (1 - uv.getY(p)) * high) / SHEET);
	}
	return box;
}
