import type { PlayerObject } from 'skinview3d';
import { Euler, Quaternion, type Object3D } from 'three';
import type { Joints, Limb } from '../joints';
import { lerp } from './ease';

export type Activity = 'swim' | 'fly';

type Turned = { rotation: { x: number; y: number; z: number } };

const armEuler = new Euler();
const armQuat = new Quaternion();

function gameArm(arm: Object3D, x: number, y: number, z: number, k: number) {
	armEuler.set(x, -y, -z, 'ZYX');
	armQuat.setFromEuler(armEuler);
	arm.quaternion.slerp(armQuat, k);
}

function approach(value: number, target: number, rate: number): number {
	const next = value + (target - value) * rate;
	return Math.abs(next - target) < 0.002 ? target : next;
}

export class ActivityPose {
	kind: Activity | null = null;
	flight = 0;
	#shown: Activity = 'swim';
	#weight = 0;

	apply(player: PlayerObject, joints: Joints | null, t: number, delta: number) {
		const step = Math.min(delta, 0.1);
		player.rotation.order = 'YXZ';
		this.#weight = approach(this.#weight, this.kind ? 1 : 0, 1 - Math.pow(0.06, step));
		this.flight = approach(this.flight, this.kind === 'fly' ? 1 : 0, 1 - Math.pow(0.18, step));
		if (this.kind) this.#shown = this.kind;
		player.scale.setScalar(1 - 0.24 * this.#weight);
		if (this.#weight <= 0) return;
		if (this.#shown === 'swim') this.#swim(player, joints, t);
		else this.#fly(player, joints, t);
	}

	#rotate(o: Turned, x: number, y: number, z: number) {
		o.rotation.x = lerp(o.rotation.x, x, this.#weight);
		o.rotation.y = lerp(o.rotation.y, y, this.#weight);
		o.rotation.z = lerp(o.rotation.z, z, this.#weight);
	}

	#bend(joints: Joints | null, limb: Limb, x: number) {
		const a = joints?.angle(limb);
		if (a) joints?.bend(limb, lerp(a.x, x, this.#weight), lerp(a.z, 0, this.#weight));
	}

	#float(player: PlayerObject, y: number) {
		player.position.x = lerp(player.position.x, 0, this.#weight);
		player.position.y = lerp(player.position.y, y, this.#weight);
	}

	#swim(player: PlayerObject, joints: Joints | null, t: number) {
		const s = player.skin;
		const swing = t * 14;
		const { x, right, left } = this.#stroke(swing % 26);
		this.#rotate(player, Math.PI / 2, -1.25, 0);
		this.#float(player, Math.sin(t * 1.3) * 0.35);
		this.#rotate(s.head, -Math.PI / 4, 0, 0);
		gameArm(s.rightArm, x, Math.PI, right, this.#weight);
		gameArm(s.leftArm, x, Math.PI, left, this.#weight);
		this.#bend(joints, 'rightArm', 0);
		this.#bend(joints, 'leftArm', 0);
		this.#rotate(s.rightLeg, 0.3 * Math.cos(swing / 3), 0, 0);
		this.#rotate(s.leftLeg, 0.3 * Math.cos(swing / 3 + Math.PI), 0, 0);
		this.#bend(joints, 'rightLeg', 0);
		this.#bend(joints, 'leftLeg', 0);
		player.cape.rotation.x = lerp(player.cape.rotation.x, 0.1, this.#weight);
	}

	#stroke(phase: number) {
		if (phase < 14) {
			const r = (phase * phase - 65 * phase) / -714;
			return { x: 0, right: Math.PI - 1.8707964 * r, left: Math.PI + 1.8707964 * r };
		}
		if (phase < 22) {
			const r = (phase - 14) / 8;
			return { x: (Math.PI / 2) * r, right: 1.2707963 + 1.8707964 * r, left: 5.012389 - 1.8707964 * r };
		}
		return { x: Math.PI / 2 - (Math.PI / 2) * ((phase - 22) / 4), right: Math.PI, left: Math.PI };
	}

	#fly(player: PlayerObject, joints: Joints | null, t: number) {
		const s = player.skin;
		const bank = Math.sin(t * 0.9);
		this.#rotate(player, 1.3 + Math.sin(t * 1.4) * 0.05, -1.15 + bank * 0.18, bank * 0.3);
		this.#float(player, Math.sin(t * 1.4) * 1.2);
		this.#rotate(s.head, -0.85, -bank * 0.15, 0);
		this.#rotate(s.rightArm, 0.18, 0, -0.32 - bank * 0.05);
		this.#rotate(s.leftArm, 0.18, 0, 0.32 - bank * 0.05);
		this.#bend(joints, 'rightArm', -0.12);
		this.#bend(joints, 'leftArm', -0.12);
		this.#rotate(s.rightLeg, 0.06, 0, -0.03);
		this.#rotate(s.leftLeg, 0.06, 0, 0.03);
		this.#bend(joints, 'rightLeg', 0.08);
		this.#bend(joints, 'leftLeg', 0.08);
	}
}
