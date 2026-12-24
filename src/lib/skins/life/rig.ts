import type { PlayerObject } from 'skinview3d';
import { attachJoints, type Joints } from '../joints';
import type { Frame } from './director';
import { lerp, TAU } from './ease';
import type { Gaze } from './gaze';
import type { Pose } from './pose';
import type { Softener } from './softener';

export class PoseRig {
	joints: Joints | null = null;
	#jointsFor: PlayerObject['skin'] | null = null;
	#soft: Softener;

	constructor(soft: Softener) {
		this.#soft = soft;
	}

	apply(player: PlayerObject, frame: Frame, gaze: Gaze, t: number) {
		const { pose, weight, full } = frame;
		const soft = this.#soft;
		const free = gaze.weight * (1 - weight);
		const face = (pose.face ?? 0) * weight;
		const wrapRaw = player.parent?.rotation.y ?? 0;
		const wrap = wrapRaw - Math.round(wrapRaw / TAU) * TAU;
		const breath = Math.sin(t * 1.7);
		const mix = (key: keyof Pose, base: number) => {
			const v = pose[key] ?? 0;
			return full.includes(key) ? base + v : base * (1 - weight * 0.6) + v * weight;
		};

		const s = player.skin;
		this.#attach(s);
		s.head.rotation.x = lerp(soft.to('head.x', mix('headX', Math.sin(t * 0.5) * 0.03 + breath * 0.012 + gaze.y * 0.45 * free)), 0.04, face);
		s.head.rotation.y = lerp(soft.to('head.y', mix('headY', Math.sin(t * 0.31) * 0.09 + gaze.x * 0.75 * free)), -wrap * 0.35, face);
		s.head.rotation.z = soft.to('head.z', mix('headZ', Math.sin(t * 0.43) * 0.02));
		s.head.position.y = breath * 0.06;

		s.rightArm.rotation.y = 0;
		s.leftArm.rotation.y = 0;
		s.rightArm.rotation.x = soft.to('rArm.x', mix('rArmX', Math.sin(t * 0.9) * 0.03));
		s.leftArm.rotation.x = soft.to('lArm.x', mix('lArmX', -Math.sin(t * 0.9) * 0.03));
		s.rightArm.rotation.z = soft.to('rArm.z', mix('rArmZ', -0.07 - (breath + 1) * 0.018));
		s.leftArm.rotation.z = soft.to('lArm.z', mix('lArmZ', 0.07 + (breath + 1) * 0.018));
		s.rightArm.position.y = -2 + breath * 0.08;
		s.leftArm.position.y = -2 + breath * 0.08;
		s.body.scale.set(1 + breath * 0.008, 1, 1 + breath * 0.02);

		s.rightLeg.rotation.x = soft.to('rLeg.x', mix('rLegX', -0.03));
		s.leftLeg.rotation.x = soft.to('lLeg.x', mix('lLegX', -0.03));
		s.rightLeg.rotation.z = soft.to('rLeg.z', mix('rLegZ', 0));
		s.leftLeg.rotation.z = soft.to('lLeg.z', mix('lLegZ', 0));
		const elbow = -0.14 - (breath + 1) * 0.015;
		this.joints?.bend('rightArm', soft.to('rElbow', mix('rElbow', elbow)), soft.to('rElbowZ', mix('rElbowZ', 0)));
		this.joints?.bend('leftArm', soft.to('lElbow', mix('lElbow', elbow)), soft.to('lElbowZ', mix('lElbowZ', 0)));
		this.joints?.bend('rightLeg', soft.to('rKnee', mix('rKnee', 0.06)));
		this.joints?.bend('leftLeg', soft.to('lKnee', mix('lKnee', 0.06)));

		player.position.x = soft.to('player.shift', mix('shift', 0));
		player.rotation.y = soft.to('player.turn', mix('turn', 0)) + soft.to('player.face', -wrap * 0.65 * face);
		player.rotation.x = soft.to('player.lean', mix('lean', 0));
		player.rotation.z = soft.to('player.tilt', mix('tilt', Math.sin(t * 0.55) * 0.012));
		player.position.y = soft.to('player.lift', mix('lift', 0));
	}

	applyCape(player: PlayerObject, frame: Frame, t: number) {
		const wind = Math.sin(t * 1.3) * 0.03 + Math.sin(t * 3.1) * 0.012;
		player.cape.rotation.x = this.#soft.to('cape', 0.2 + wind + (frame.pose.cape ?? 0) * frame.weight);
	}

	#attach(skin: PlayerObject['skin']) {
		if (this.#jointsFor !== skin) {
			this.joints = attachJoints(skin);
			this.#jointsFor = skin;
		}
		this.joints?.sync();
	}
}
