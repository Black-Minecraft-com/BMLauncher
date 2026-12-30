import type { PlayerObject } from 'skinview3d';
import { beatNow } from '../../music/beat.ts';
import { groovePose, type GroovePose } from './groovePose.ts';

const IN = 2.5;
const OUT = 5;
const FRESH = 1200;

let last = { power: 0, at: -FRESH };

export class Groove {
	#power: number | null = null;
	#pose: GroovePose = groovePose(0);

	apply(player: PlayerObject, delta: number, free = true): GroovePose | null {
		const beat = beatNow();
		const want = beat !== null && free ? 1 : 0;
		const now = performance.now();
		const was = this.#power ?? (now - last.at < FRESH ? last.power : 0);
		this.#power = was + (want - was) * (1 - Math.exp(-delta * (want ? IN : OUT)));
		last = { power: this.#power, at: now };
		if (this.#power < 0.004) return null;
		if (beat !== null) this.#pose = groovePose(beat);
		const p = this.#pose;
		const k = this.#power;
		const s = player.skin;
		s.head.rotateX(p.headX * k);
		s.head.rotateY(p.headY * k);
		s.head.rotateZ(p.headZ * k);
		s.rightArm.rotateZ(p.rArmZ * k);
		s.rightArm.rotateX(p.rArmX * k);
		s.leftArm.rotateZ(p.lArmZ * k);
		s.leftArm.rotateX(p.lArmX * k);
		s.rightLeg.rotateZ(p.rLegZ * k);
		s.rightLeg.rotateX(p.rLegX * k);
		s.leftLeg.rotateZ(p.lLegZ * k);
		s.leftLeg.rotateX(p.lLegX * k);
		return { ...p, turn: p.turn * k, tilt: p.tilt * k, shift: p.shift * k, lift: p.lift * k };
	}
}
