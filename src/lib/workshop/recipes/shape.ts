import { BufferAttribute, BufferGeometry, Color, Matrix4, Vector3 } from 'three';
import type { Block } from './api.ts';

export type Sheet = { width: number; height: number };
export type Quad = { at: number[][]; uv: number[][]; tint?: number };
type Vec = readonly number[];

const SIDES: Record<string, (a: Vec, b: Vec) => number[][]> = {
	down: ([x, y, z], [X, , Z]) => [[x, y, Z], [x, y, z], [X, y, z], [X, y, Z]],
	up: ([x, , z], [X, Y, Z]) => [[x, Y, z], [x, Y, Z], [X, Y, Z], [X, Y, z]],
	north: ([x, y, z], [X, Y]) => [[X, Y, z], [X, y, z], [x, y, z], [x, Y, z]],
	south: ([x, y], [X, Y, Z]) => [[x, Y, Z], [x, y, Z], [X, y, Z], [X, Y, Z]],
	west: ([x, y, z], [, Y, Z]) => [[x, Y, z], [x, y, z], [x, y, Z], [x, Y, Z]],
	east: ([, y, z], [X, Y, Z]) => [[X, Y, Z], [X, y, Z], [X, y, z], [X, Y, z]]
};

const UVS: Record<string, (a: Vec, b: Vec) => number[]> = {
	down: ([x, , z], [X, , Z]) => [x, 16 - Z, X, 16 - z],
	up: ([x, , z], [X, , Z]) => [x, z, X, Z],
	north: ([x, y], [X, Y]) => [16 - X, 16 - Y, 16 - x, 16 - y],
	south: ([x, y], [X, Y]) => [x, 16 - Y, X, 16 - y],
	west: ([, y, z], [, Y, Z]) => [z, 16 - Y, Z, 16 - y],
	east: ([, y, z], [, Y, Z]) => [16 - Z, 16 - Y, 16 - z, 16 - y]
};

const AXES: Record<string, Vec> = { x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] };
const RADIANS = Math.PI / 180;

function turned(rotation: NonNullable<Block['rotation']>): Matrix4 {
	const [x, y, z] = rotation.origin;
	const spin = new Matrix4();
	const angles = rotation.axis ? { [rotation.axis]: rotation.angle ?? 0 } : { z: rotation.z ?? 0, y: rotation.y ?? 0, x: rotation.x ?? 0 };
	for (const [axis, angle] of Object.entries(angles)) spin.multiply(new Matrix4().makeRotationAxis(new Vector3(...AXES[axis]), angle * RADIANS));
	if (rotation.rescale && rotation.axis) {
		const grow = 1 / Math.cos((rotation.angle ?? 0) * RADIANS);
		const [sx, sy, sz] = AXES[rotation.axis].map((on) => (on ? 1 : grow));
		spin.multiply(new Matrix4().makeScale(sx, sy, sz));
	}
	return new Matrix4().makeTranslation(x, y, z).multiply(spin).multiply(new Matrix4().makeTranslation(-x, -y, -z));
}

const corners = ([u, v, U, V]: Vec, spin = 0): number[][] => {
	const list = [[u, v], [u, V], [U, V], [U, v]];
	return list.map((_, i) => list[(i + spin) % 4]);
};

function skinOf(texture: string, skins: Record<string, string>): string | null {
	let name = texture;
	for (let i = 0; i < 12; i++) {
		if (name.startsWith('#')) name = skins[name.slice(1)] ?? '';
		else if (skins[name] && !name.includes('/')) name = skins[name];
		else break;
	}
	return name.includes('/') ? name.replace(/^minecraft:/, '') : null;
}

export function blockQuads(blocks: readonly Block[], skins: Record<string, string>): Map<string, Quad[]> {
	const out = new Map<string, Quad[]>();
	for (const { from, to, faces, rotation } of blocks) {
		const spin = rotation && turned(rotation);
		for (const [side, face] of Object.entries(faces)) {
			const skin = face && skinOf(face.texture, skins);
			if (!skin || !SIDES[side]) continue;
			const at = SIDES[side](from, to).map((p) => (spin ? new Vector3(...p).applyMatrix4(spin).toArray() : p));
			const uv = corners(face.uv ?? UVS[side](from, to), (face.rotation ?? 0) / 90).map(([u, v]) => [u / 16, v / 16]);
			out.set(skin, [...(out.get(skin) ?? []), { at, uv, tint: face.tintindex }]);
		}
	}
	return out;
}

export type Box = { at: Vec; size: Vec; uv: Vec; grow?: number; pivot?: Vec; turn?: Vec; only?: readonly string[] };

export function boxQuads(boxes: readonly Box[], sheet: Sheet, place: Matrix4): Quad[] {
	return boxes.flatMap(({ at: [x, y, z], size: [w, h, d], uv: [u, v], grow = 0, pivot = [0, 0, 0], turn = [0, 0, 0], only }) => {
		const from = [-x - w - grow, -y - h - grow, z - grow];
		const to = [-x + grow, -y + grow, z + d + grow];
		const rects: Record<string, number[]> = {
			up: [u + d, v + d, u + d + w, v],
			down: [u + d + w, v + d, u + d + 2 * w, v],
			east: [u, v + d, u + d, v + d + h],
			north: [u + d, v + d, u + d + w, v + d + h],
			west: [u + d + w, v + d, u + 2 * d + w, v + d + h],
			south: [u + 2 * d + w, v + d, u + 2 * d + 2 * w, v + d + h]
		};
		const move = new Matrix4().makeTranslation(pivot[0], pivot[1], pivot[2]);
		for (const [i, axis] of ['z', 'y', 'x'].entries()) move.multiply(new Matrix4().makeRotationAxis(new Vector3(...AXES[axis]), turn[2 - i]));
		const total = place.clone().multiply(move).multiply(new Matrix4().makeScale(-1, -1, 1));
		return Object.entries(rects)
			.filter(([side]) => (!only || only.includes(side)) && (w || !['up', 'down', 'north', 'south'].includes(side)))
			.map(([side, rect]) => {
				const flat = side === 'up' || side === 'down';
				const points = SIDES[side](from, to);
				return {
					at: points.map((p) => new Vector3(...p).applyMatrix4(total).toArray()),
					uv: corners(flat ? [rect[2], rect[3], rect[0], rect[1]] : rect).map(([a, b]) => [a / sheet.width, b / sheet.height])
				};
			});
	});
}

const EDGES: readonly [number, number, (x: number, y: number) => number[][]][] = [
	[0, -1, (x, y) => [[x, y, 0], [x, y, 1], [x + 1, y, 1], [x + 1, y, 0]]],
	[0, 1, (x, y) => [[x, y + 1, 1], [x, y + 1, 0], [x + 1, y + 1, 0], [x + 1, y + 1, 1]]],
	[-1, 0, (x, y) => [[x, y, 0], [x, y + 1, 0], [x, y + 1, 1], [x, y, 1]]],
	[1, 0, (x, y) => [[x + 1, y, 1], [x + 1, y + 1, 1], [x + 1, y + 1, 0], [x + 1, y, 0]]]
];

export function flatQuads(solid: (x: number, y: number) => boolean, side: number): Quad[] {
	const dot = 16 / side;
	const place = ([x, y, z]: number[]) => [x * dot, 16 - y * dot, 7.5 + z];
	const whole = corners([0, 0, 1, 1]);
	const quads: Quad[] = [
		{ at: SIDES.south([0, 0, 7.5], [16, 16, 8.5]), uv: whole },
		{ at: SIDES.north([0, 0, 7.5], [16, 16, 8.5]), uv: corners([1, 0, 0, 1]) }
	];
	for (let y = 0; y < side; y++)
		for (let x = 0; x < side; x++) {
			if (!solid(x, y)) continue;
			for (const [dx, dy, edge] of EDGES) {
				if (solid(x + dx, y + dy)) continue;
				const uv = [(x + 0.5) / side, (y + 0.5) / side];
				quads.push({ at: edge(x, y).map(place), uv: [uv, uv, uv, uv] });
			}
		}
	return quads;
}

export function geometryOf(quads: readonly Quad[], tint: (index: number | undefined) => number | null): BufferGeometry {
	const spots: number[] = [];
	const uvs: number[] = [];
	const colors: number[] = [];
	const color = new Color();
	for (const { at, uv, tint: index } of quads) {
		color.set(tint(index) ?? 0xffffff);
		for (const i of [0, 1, 2, 0, 2, 3]) {
			spots.push(...at[i]);
			uvs.push(...uv[i]);
			colors.push(color.r, color.g, color.b);
		}
	}
	const geometry = new BufferGeometry();
	geometry.setAttribute('position', new BufferAttribute(new Float32Array(spots), 3));
	geometry.setAttribute('uv', new BufferAttribute(new Float32Array(uvs), 2));
	geometry.setAttribute('color', new BufferAttribute(new Float32Array(colors), 3));
	geometry.computeVertexNormals();
	return geometry;
}
