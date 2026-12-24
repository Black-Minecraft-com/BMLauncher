import { Matrix4, Vector3, type Quaternion, type BufferAttribute, type BufferGeometry } from 'three';
import { Bow, BOW_REACH, ROOT, Slice } from '../bendyLimb.ts';

const STEP = 0.5;

const point = new Vector3();
const ray = new Vector3();

export function sleeveCuts(joint: number): [number, number][] {
	const cuts: [number, number][] = [[joint + ROOT, Infinity]];
	for (let top = joint + ROOT; top > joint - BOW_REACH; top -= STEP) cuts.push([top - STEP, top]);
	cuts.push([-Infinity, joint - BOW_REACH]);
	return cuts;
}

export class BendySleeve {
	readonly #geometry: BufferGeometry;
	readonly #rest: Float32Array;
	readonly #restNormals: Float32Array;
	readonly #bow = new Bow();
	readonly #slice = new Slice();
	readonly #into = new Matrix4();
	readonly #back = new Matrix4();

	constructor(geometry: BufferGeometry) {
		this.#geometry = geometry;
		this.#rest = Float32Array.from(geometry.attributes.position.array);
		this.#restNormals = Float32Array.from(geometry.attributes.normal.array);
		geometry.computeBoundingSphere();
		if (geometry.boundingSphere) geometry.boundingSphere.radius += 6;
	}

	bend(x: number, z: number, root: Quaternion, into: Matrix4) {
		if (!this.#bow.set(x, z, root) && into.equals(this.#into)) return;
		this.#into.copy(into);
		this.#back.copy(into).invert();
		const position = this.#geometry.attributes.position as BufferAttribute;
		const normal = this.#geometry.attributes.normal as BufferAttribute;
		for (let i = 0; i < position.count; i++) {
			point.fromArray(this.#rest, i * 3).applyMatrix4(into);
			this.#bow.slice(point.y, this.#slice);
			point.setY(0).applyMatrix3(this.#slice.turn).add(this.#slice.at).applyMatrix4(this.#back);
			ray.fromArray(this.#restNormals, i * 3).transformDirection(into).applyMatrix3(this.#slice.turn).transformDirection(this.#back);
			position.setXYZ(i, point.x, point.y, point.z);
			normal.setXYZ(i, ray.x, ray.y, ray.z);
		}
		position.needsUpdate = true;
		normal.needsUpdate = true;
	}
}
