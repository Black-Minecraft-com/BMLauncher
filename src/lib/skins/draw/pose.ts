import { type Object3D, Quaternion, Vector3 } from 'three';
import type { PartName } from './layout.ts';

export type Joint = Exclude<PartName, 'body'>;
export type Pose = Partial<Record<Joint, [number, number, number, number]>>;

export const JOINTS: readonly Joint[] = ['head', 'rightArm', 'leftArm', 'rightLeg', 'leftLeg'];

const DOWN = new Vector3(0, -1, 0);
const LEG_REACH = 1.75;
const HEAD = { x: 0.95, y: 1.35, z: 0.6 };
const HEAD_SPEED = 0.011;

const clamp = (v: number, most: number) => Math.max(-most, Math.min(most, v));

export function follow(from: Vector3, x: number, y: number): Vector3 {
	const reach = from.length();
	const side = Math.hypot(x, y);
	if (side >= reach) return new Vector3(x, y, 0).multiplyScalar(reach / side);
	return new Vector3(x, y, Math.sqrt(reach * reach - side * side) * (from.z < 0 ? -1 : 1));
}

export function swing(start: Quaternion, from: Vector3, to: Vector3, reach = Math.PI): Quaternion {
	const turned = new Quaternion().setFromUnitVectors(from.clone().normalize(), to.clone().normalize()).multiply(start);
	const limb = DOWN.clone().applyQuaternion(turned);
	const angle = limb.angleTo(DOWN);
	if (angle <= reach) return turned;
	const axis = limb.clone().cross(DOWN);
	if (axis.lengthSq() < 1e-6) return start.clone();
	return new Quaternion().setFromAxisAngle(axis.normalize(), angle - reach).multiply(turned);
}

export function nod(head: Object3D, dx: number, dy: number, spin: number) {
	const { rotation } = head;
	rotation.set(
		clamp(rotation.x + dy * HEAD_SPEED * Math.cos(spin), HEAD.x),
		clamp(rotation.y + dx * HEAD_SPEED, HEAD.y),
		clamp(rotation.z + dy * HEAD_SPEED * Math.sin(spin), HEAD.z)
	);
}

export class Grip {
	readonly part: Joint;
	#joint: Object3D;
	#start: Quaternion;
	#from: Vector3;
	#view: Quaternion;
	#parent: Quaternion;

	constructor(part: Joint, joint: Object3D, point: Vector3, view: Quaternion) {
		this.part = part;
		this.#joint = joint;
		this.#start = joint.quaternion.clone();
		this.#view = view.clone();
		this.#parent = joint.parent!.getWorldQuaternion(new Quaternion()).invert();
		this.#from = point.clone().sub(joint.getWorldPosition(new Vector3())).applyQuaternion(view.clone().invert());
	}

	pull(right: number, up: number) {
		const to = follow(this.#from, this.#from.x + right, this.#from.y + up);
		const home = (v: Vector3) => v.clone().applyQuaternion(this.#view).applyQuaternion(this.#parent);
		const reach = this.part === 'leftLeg' || this.part === 'rightLeg' ? LEG_REACH : Math.PI;
		this.#joint.quaternion.copy(swing(this.#start, home(this.#from), home(to), reach));
	}
}
