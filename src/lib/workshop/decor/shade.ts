import { Float32BufferAttribute, type BufferGeometry } from 'three';

export type Solid = { from: [number, number, number]; to: [number, number, number] };

const STEPS = [0.15, 0.4, 0.75];
const LIFT = 0.4;
const EDGE = 0.01;

const RAYS = Array.from({ length: 48 }, (_, i) => {
	const y = 1 - (2 * i + 1) / 48;
	const ring = Math.sqrt(1 - y * y);
	const turn = i * Math.PI * (3 - Math.sqrt(5));
	return [Math.cos(turn) * ring, y, Math.sin(turn) * ring] as const;
});

const inside = (solids: Solid[], x: number, y: number, z: number) =>
	solids.some(({ from, to }) => x > from[0] + EDGE && x < to[0] - EDGE && y > from[1] + EDGE && y < to[1] - EDGE && z > from[2] + EDGE && z < to[2] - EDGE);

export function closed(solids: Solid[], spot: readonly number[], normal: readonly number[], reach: number): number {
	const [x, y, z] = spot.map((n, i) => n + normal[i] * LIFT);
	let all = 0;
	let shut = 0;
	for (const [dx, dy, dz] of RAYS) {
		const lean = dx * normal[0] + dy * normal[1] + dz * normal[2];
		if (lean <= 0.05) continue;
		all += lean;
		const hit = STEPS.findIndex((s) => inside(solids, x + dx * reach * s, y + dy * reach * s, z + dz * reach * s));
		if (hit >= 0) shut += lean * (1 - hit * 0.25);
	}
	return shut / all;
}

function each(shape: BufferGeometry, at: [number, number, number], solids: Solid[], reach: number, write: (shut: number) => number[]): number[] {
	const [spots, normals] = [shape.getAttribute('position'), shape.getAttribute('normal')];
	return Array.from({ length: spots.count }, (_, i) =>
		write(closed(solids, [spots.getX(i) + at[0], spots.getY(i) + at[1], spots.getZ(i) + at[2]], [normals.getX(i), normals.getY(i), normals.getZ(i)], reach))
	).flat();
}

export function shaded<T extends BufferGeometry>(shape: T, at: [number, number, number], solids: Solid[], light: number, reach = 14): T {
	const tint = each(shape, at, solids, reach, (shut) => Array(3).fill(light * Math.max(0.16, 1 - shut * 1.45)));
	shape.setAttribute('color', new Float32BufferAttribute(tint, 3));
	return shape;
}

export function shadow<T extends BufferGeometry>(shape: T, at: [number, number, number], solids: Solid[], reach: number): T {
	shape.setAttribute('color', new Float32BufferAttribute(each(shape, at, solids, reach, (shut) => [0, 0, 0, Math.min(0.78, 0.24 + shut * 1.25)]), 4));
	return shape;
}
