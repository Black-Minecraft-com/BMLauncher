import { Group, Mesh, Quaternion } from 'three';
import type { SkinObject } from 'skinview3d';
import { BendyLimb } from './bendyLimb.ts';

export type Limb = 'rightArm' | 'leftArm' | 'rightLeg' | 'leftLeg';

type Spec = { inner: [number, number]; outer: [number, number]; arm: boolean };

const SPECS: Record<Limb, Spec> = {
	rightArm: { inner: [40, 16], outer: [40, 32], arm: true },
	leftArm: { inner: [32, 48], outer: [48, 48], arm: true },
	rightLeg: { inner: [0, 16], outer: [0, 32], arm: false },
	leftLeg: { inner: [16, 48], outer: [0, 48], arm: false }
};

const DEEP = 4;
const OUTER = 0.5;
export const AHEAD = 1.01;
const ARM_AHEAD = 1.03;

export function setApart({ leftLeg, leftArm, rightArm }: Pick<SkinObject, 'leftLeg' | 'leftArm' | 'rightArm'>) {
	leftLeg.innerLayer.scale.z = leftLeg.outerLayer.scale.z = AHEAD;
	for (const arm of [leftArm, rightArm]) arm.innerLayer.scale.z = arm.outerLayer.scale.z = ARM_AHEAD;
}

const straight = new Quaternion();
const root = new Quaternion();

export function rootOf(skin: SkinObject, limb: Limb): Quaternion {
	return SPECS[limb].arm ? straight : root.copy(skin[limb].quaternion).invert().multiply(skin.body.quaternion);
}

class Layer {
	readonly mesh: Mesh;
	#limb: BendyLimb | null = null;

	constructor(
		readonly origin: Mesh,
		readonly corner: [number, number],
		readonly grow: number
	) {
		this.mesh = new Mesh(undefined, origin.material);
	}

	shape(wide: number, stretch: number) {
		this.#limb?.dispose();
		this.#limb = new BendyLimb({ wide, deep: DEEP, grow: this.grow, stretch }, this.corner);
		this.mesh.geometry = this.#limb.geometry;
	}

	bend(x: number, z: number, from: Quaternion) {
		this.#limb?.bend(x, z, from);
	}

	replace() {
		this.mesh.visible = this.origin.visible;
		this.origin.visible = false;
	}
}

type Built = { limb: Limb; arm: boolean; layers: Layer[]; joint: Group };

export type Joints = {
	bend: (limb: Limb, angle: number, side?: number) => void;
	angle: (limb: Limb) => { x: number; z: number } | null;
	sync: () => void;
	settle: () => void;
};

export function attachJoints(skin: SkinObject): Joints {
	const built = new Map<Limb, Built>();
	let slim: boolean | null = null;
	const isSlim = () => skin.modelType === 'slim';

	for (const limb of Object.keys(SPECS) as Limb[]) {
		const part = skin[limb];
		const spec = SPECS[limb];
		const pivot = part.innerLayer.parent;
		if (!pivot) continue;
		const layers = [new Layer(part.innerLayer as Mesh, spec.inner, 0), new Layer(part.outerLayer as Mesh, spec.outer, OUTER)];
		const joint = new Group();
		joint.name = 'bend';
		pivot.add(...layers.map(({ mesh }) => mesh), joint);
		built.set(limb, { limb, arm: spec.arm, layers, joint });
	}

	function shape() {
		slim = isSlim();
		for (const { limb, arm, layers } of built.values()) {
			for (const layer of layers) layer.shape(arm && slim ? 3 : 4, arm ? ARM_AHEAD : limb === 'leftLeg' ? AHEAD : 1);
		}
		settle();
	}

	function settle() {
		for (const { limb, layers, joint } of built.values()) {
			const from = rootOf(skin, limb);
			for (const layer of layers) layer.bend(joint.rotation.x, joint.rotation.z, from);
		}
	}

	function sync() {
		if (isSlim() !== slim) shape();
		for (const { layers } of built.values()) {
			if (layers.some(({ origin }) => origin.visible)) layers.forEach((layer) => layer.replace());
		}
	}

	shape();
	sync();

	return {
		bend(limb, angle, side = 0) {
			built.get(limb)?.joint.rotation.set(angle, 0, side);
		},
		angle(limb) {
			const b = built.get(limb);
			return b ? { x: b.joint.rotation.x, z: b.joint.rotation.z } : null;
		},
		sync,
		settle
	};
}
