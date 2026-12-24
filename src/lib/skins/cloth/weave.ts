import { BoxGeometry, Sphere, Vector3, type BufferAttribute, type BufferGeometry } from 'three';
import type { Hang } from './hang.ts';

const WIDE = 10;
const LONG = 16;
const THICK = 1;
const FACES = [
	[1, LONG],
	[1, LONG],
	[WIDE, 1],
	[WIDE, 1],
	[WIDE, LONG],
	[WIDE, LONG]
] as const;

export function weave(stiff: BufferGeometry): BufferGeometry {
	const cloth = new BoxGeometry(WIDE, LONG, THICK, WIDE, LONG, 1);
	const from = stiff.attributes.uv;
	const uv = cloth.attributes.uv as BufferAttribute;
	let at = 0;
	FACES.forEach(([across, along], face) => {
		const corner = (i: number, axis: 0 | 1) => (axis ? from.getY(face * 4 + i) : from.getX(face * 4 + i));
		for (let y = 0; y <= along; y++) {
			for (let x = 0; x <= across; x++) {
				const [h, v] = [x / across, y / along];
				const mix = (axis: 0 | 1) => (corner(0, axis) * (1 - h) + corner(1, axis) * h) * (1 - v) + (corner(2, axis) * (1 - h) + corner(3, axis) * h) * v;
				uv.setXY(at++, mix(0), mix(1));
			}
		}
	});
	cloth.boundingSphere = new Sphere(new Vector3(), 26);
	return cloth;
}

export class Drape {
	readonly #cloth: BufferGeometry;
	readonly #rest: Float32Array;
	readonly #rows = new Float64Array((LONG + 1) * 4);

	constructor(cloth: BufferGeometry) {
		this.#cloth = cloth;
		this.#rest = Float32Array.from(cloth.attributes.position.array);
	}

	shape(hang: Hang) {
		this.#lay(hang);
		const rows = this.#rows;
		const spot = this.#cloth.attributes.position as BufferAttribute;
		const puff = 0.45 + hang.stir * 0.8;
		for (let i = 0; i < spot.count; i++) {
			const x = this.#rest[i * 3];
			const share = (LONG / 2 - this.#rest[i * 3 + 1]) / LONG;
			const deep = this.#rest[i * 3 + 2] + THICK / 2;
			const row = Math.round(share * LONG) * 4;
			const fold = (0.5 - 0.5 * Math.cos(x * 0.95 + hang.time * 0.8 + share * 0.9)) * puff * share;
			const away = deep + fold;
			spot.setXYZ(
				i,
				x * (1 + share * 0.05) + rows[row + 2],
				LONG / 2 + rows[row] + away * Math.sin(rows[row + 3]),
				rows[row + 1] - THICK / 2 + away * Math.cos(rows[row + 3])
			);
		}
		spot.needsUpdate = true;
		this.#cloth.computeVertexNormals();
	}

	#lay(hang: Hang) {
		const root = hang.angles[0];
		const wave = 0.07 + hang.stir * 0.2;
		let y = 0;
		let z = 0;
		let x = 0;
		for (let r = 0; r <= LONG; r++) {
			const share = r / LONG;
			const ripple = Math.sin(hang.sway - share * 5) * wave * share;
			const bend = Math.max(Math.min(0.02, root), hang.at(share) + ripple) - root;
			if (r) {
				y -= Math.cos(bend);
				z += Math.sin(bend);
				x += Math.sin(hang.side * share);
			}
			this.#rows.set([y, z, x, bend], r * 4);
		}
	}
}
