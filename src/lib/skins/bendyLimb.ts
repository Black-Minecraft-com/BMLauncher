import { BoxGeometry, BufferAttribute, Euler, Matrix3, Matrix4, Quaternion, Sphere, Vector3 } from 'three';

const HIGH = 12;
const ROWS = 24;
export const BOW_REACH = 2.5;
export const ROOT = HIGH / 2;
const FULLNESS = 0.7;

type Size = { wide: number; deep: number; grow: number; stretch: number };
type Corner = readonly [number, number];

const DOWN = new Vector3(0, -1, 0);
const still = new Quaternion();
const part = new Quaternion();
const matrix = new Matrix4();

export class Slice {
	readonly turn = new Matrix3();
	readonly at = new Vector3();
}

export class Bow {
	readonly #whole = new Quaternion();
	readonly #along = DOWN.clone();
	readonly #inward = new Vector3();
	readonly #root = new Quaternion();
	#x = 0;
	#z = 0;
	#angle = 0;
	#dip = 0;

	set(x: number, z: number, root: Quaternion = still): boolean {
		if (Math.abs(x - this.#x) < 1e-4 && Math.abs(z - this.#z) < 1e-4 && root.angleTo(this.#root) < 1e-4) return false;
		this.#x = x;
		this.#z = z;
		this.#root.copy(root);
		this.#whole.setFromEuler(new Euler(x, 0, z));
		this.#along.copy(DOWN).applyQuaternion(this.#whole);
		this.#angle = DOWN.angleTo(this.#along);
		this.#inward.copy(this.#along).sub(DOWN);
		this.#dip = (BOW_REACH * this.#inward.length()) / 4;
		if (this.#dip > 1e-6) this.#inward.normalize();
		return true;
	}

	slice(y: number, { turn, at }: Slice) {
		if (y > BOW_REACH) {
			const near = Math.min(1, (y - BOW_REACH) / (ROOT - BOW_REACH));
			turn.setFromMatrix4(matrix.makeRotationFromQuaternion(part.slerpQuaternions(still, this.#root, near * near * (3 - 2 * near))));
			at.set(0, Math.max(0, y - ROOT), 0).applyMatrix3(turn);
			at.y += Math.min(y, ROOT);
			return;
		}
		const angle = this.#angle;
		const t = Math.min(1, Math.max(0, (BOW_REACH - y) / (2 * BOW_REACH)));
		const share = angle > 1e-4 ? Math.atan2(t * Math.sin(angle), 1 - t + t * Math.cos(angle)) / angle : t;
		turn.setFromMatrix4(matrix.makeRotationFromQuaternion(part.slerpQuaternions(still, this.#whole, share)));
		if (t === 1) at.copy(this.#along).multiplyScalar(-y);
		else
			at.set(0, BOW_REACH * (1 - t) ** 2, 0)
				.addScaledVector(this.#along, BOW_REACH * t * t)
				.addScaledVector(this.#inward, -4 * t * (1 - t) * this.#dip * FULLNESS);
	}
}

export class BendyLimb {
	readonly geometry: BoxGeometry;
	readonly #rest: Float32Array;
	readonly #restNormals: Float32Array;
	readonly #rows: Uint8Array;
	readonly #heights: Float32Array;
	readonly #slices = Array.from({ length: ROWS + 1 }, () => new Slice());
	readonly #bow = new Bow();

	constructor({ wide, deep, grow, stretch }: Size, [u, v]: Corner) {
		const box = new BoxGeometry(wide + grow, HIGH + grow, (deep + grow) * stretch, wide, ROWS, deep);
		this.geometry = box;
		paintBox(box, u, v, wide, deep);
		box.boundingSphere = new Sphere(new Vector3(), HIGH);
		this.#rest = Float32Array.from(box.attributes.position.array);
		this.#restNormals = Float32Array.from(box.attributes.normal.array);
		const top = (HIGH + grow) / 2;
		this.#heights = Float32Array.from({ length: ROWS + 1 }, (_, i) => top - (i * (HIGH + grow)) / ROWS);
		this.#rows = Uint8Array.from({ length: this.#rest.length / 3 }, (_, i) => Math.round(((top - this.#rest[i * 3 + 1]) / (HIGH + grow)) * ROWS));
	}

	bend(x: number, z: number, root?: Quaternion) {
		if (!this.#bow.set(x, z, root)) return;
		this.#slices.forEach((slice, i) => this.#bow.slice(this.#heights[i], slice));
		const position = this.geometry.attributes.position as BufferAttribute;
		const normal = this.geometry.attributes.normal as BufferAttribute;
		const p = new Vector3();
		for (let i = 0; i < this.#rows.length; i++) {
			const { turn, at } = this.#slices[this.#rows[i]];
			p.set(this.#rest[i * 3], 0, this.#rest[i * 3 + 2]).applyMatrix3(turn).add(at);
			position.setXYZ(i, p.x, p.y, p.z);
			p.fromArray(this.#restNormals, i * 3).applyMatrix3(turn);
			normal.setXYZ(i, p.x, p.y, p.z);
		}
		position.needsUpdate = true;
		normal.needsUpdate = true;
	}

	dispose() {
		this.geometry.dispose();
	}
}

function paintBox(box: BoxGeometry, u: number, v: number, wide: number, deep: number) {
	const low = v + deep + HIGH;
	const side = v + deep;
	const faces = [
		[u + wide + deep, side, u + wide + deep * 2, low],
		[u, side, u + deep, low],
		[u + deep, v, u + wide + deep, side],
		[u + wide + deep, side, u + wide * 2 + deep, v],
		[u + deep, side, u + wide + deep, low],
		[u + wide + deep * 2, side, u + wide * 2 + deep * 2, low]
	];
	const uv = box.attributes.uv as BufferAttribute;
	const index = box.index as BufferAttribute;
	box.groups.forEach(({ start, count }, face) => {
		const [left, top, right, bottom] = faces[face];
		const seen = new Set<number>();
		for (let i = start; i < start + count; i++) seen.add(index.getX(i));
		for (const i of seen) uv.setXY(i, (left + (right - left) * uv.getX(i)) / 64, 1 - (bottom + (top - bottom) * uv.getY(i)) / 64);
	});
	uv.needsUpdate = true;
}
