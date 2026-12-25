import { BufferGeometry, Float32BufferAttribute } from 'three';
import type { Bit, Side } from './doll.ts';

type Spot = [number, number, number];

const CORNERS: Record<Side, [Spot, Spot, Spot, Spot, Spot]> = {
	south: [[0, 1, 1], [1, 1, 1], [1, 0, 1], [0, 0, 1], [0, 0, 1]],
	north: [[1, 1, 0], [0, 1, 0], [0, 0, 0], [1, 0, 0], [0, 0, -1]],
	east: [[1, 1, 1], [1, 1, 0], [1, 0, 0], [1, 0, 1], [1, 0, 0]],
	west: [[0, 1, 0], [0, 1, 1], [0, 0, 1], [0, 0, 0], [-1, 0, 0]],
	up: [[0, 1, 0], [1, 1, 0], [1, 1, 1], [0, 1, 1], [0, 1, 0]],
	down: [[0, 0, 1], [1, 0, 1], [1, 0, 0], [0, 0, 0], [0, -1, 0]]
};
const SIDES = Object.keys(CORNERS) as Side[];

class Mold {
	#at: number[] = [];
	#uv: number[] = [];
	#normal: number[] = [];
	#index: number[] = [];

	face(side: Side, from: number[], to: number[], [u0, v0, u1, v1]: readonly number[]) {
		const start = this.#at.length / 3;
		const corners = CORNERS[side];
		for (let i = 0; i < 4; i++) {
			this.#at.push(...corners[i].map((far, axis) => (far ? to[axis] : from[axis]) - 8));
			this.#normal.push(...corners[4]);
			this.#uv.push((i === 1 || i === 2 ? u1 : u0) / 16, 1 - (i > 1 ? v1 : v0) / 16);
		}
		this.#index.push(start, start + 3, start + 2, start, start + 2, start + 1);
	}

	get geometry(): BufferGeometry {
		const out = new BufferGeometry();
		out.setAttribute('position', new Float32BufferAttribute(this.#at, 3));
		out.setAttribute('normal', new Float32BufferAttribute(this.#normal, 3));
		out.setAttribute('uv', new Float32BufferAttribute(this.#uv, 2));
		out.setIndex(this.#index);
		return out;
	}
}

export function bitsShape(bits: readonly Bit[]): BufferGeometry {
	const mold = new Mold();
	for (const { from, to, faces } of bits) for (const side of SIDES) mold.face(side, from, to, faces[side].uv);
	return mold.geometry;
}

export function flatShape({ data, width, height }: ImageData): BufferGeometry {
	const mold = new Mold();
	const [w, h] = [16 / width, 16 / height];
	const full = (x: number, y: number) => x >= 0 && y >= 0 && x < width && y < height && data[(y * width + x) * 4 + 3] > 25;
	for (let y = 0; y < height; y++)
		for (let x = 0; x < width; x++) {
			if (!full(x, y)) continue;
			const from = [x * w, 16 - (y + 1) * h, 7.5];
			const to = [(x + 1) * w, 16 - y * h, 8.5];
			const spot = [(x + 0.1) * w, (y + 0.1) * h, (x + 0.9) * w, (y + 0.9) * h];
			mold.face('south', from, to, spot);
			mold.face('north', from, to, spot);
			if (!full(x + 1, y)) mold.face('east', from, to, spot);
			if (!full(x - 1, y)) mold.face('west', from, to, spot);
			if (!full(x, y - 1)) mold.face('up', from, to, spot);
			if (!full(x, y + 1)) mold.face('down', from, to, spot);
		}
	return mold.geometry;
}
