import type { PlayerObject } from 'skinview3d';
import type { Material, Mesh } from 'three';
import { clamp } from './ease';

export type HitPart = 'head' | 'body' | 'rightArm' | 'leftArm' | 'rightLeg' | 'leftLeg';

type Tinted = Material & { color?: { setRGB: (r: number, g: number, b: number) => void } };

export class HurtReaction {
	#at = -10;
	#part: HitPart = 'body';
	#power = 0;
	#side = 0;
	#materials: Material[] | null = null;

	hit(part: HitPart, power: number, side: number, time: number) {
		this.#at = time;
		this.#part = part;
		this.#power = clamp(power, 0.3, 2.2);
		this.#side = side;
	}

	apply(player: PlayerObject, t: number) {
		const since = t - this.#at;
		if (since >= 1.2) {
			player.position.z = 0;
			if (this.#materials) this.#tint(player, 0);
			return;
		}
		const s = player.skin;
		const part = this.#part;
		const d = Math.exp(-since * 6.5) * this.#power;
		const jolt = Math.sin(Math.min(1, since * 9) * Math.PI) * this.#power;
		const onHead = part === 'head' ? 1 : 0.35;
		s.head.rotation.x -= 0.75 * d * onHead;
		s.head.rotation.z += this.#side * 0.3 * d * onHead;
		player.rotation.x -= 0.32 * d * (part === 'body' ? 1.3 : 1);
		player.rotation.z += this.#side * 0.16 * d;
		player.position.z = -1.6 * d;
		player.position.y += 0.7 * jolt * (since < 0.35 ? 1 : 0);
		s.rightArm.rotation.z -= 0.55 * d * (part === 'rightArm' ? 2 : 1);
		s.leftArm.rotation.z += 0.55 * d * (part === 'leftArm' ? 2 : 1);
		s.rightArm.rotation.x += 0.35 * d;
		s.leftArm.rotation.x += 0.35 * d;
		if (part === 'rightLeg') s.rightLeg.rotation.x += 0.7 * d;
		if (part === 'leftLeg') s.leftLeg.rotation.x += 0.7 * d;
		this.#tint(player, since < 0.45 ? 1 - since / 0.45 : 0);
	}

	#tint(player: PlayerObject, flash: number) {
		this.#materials ??= this.#collect(player);
		const g = 1 - 0.62 * flash;
		for (const m of this.#materials) (m as Tinted).color?.setRGB(1, g, g);
	}

	#collect(player: PlayerObject): Material[] {
		const found = new Set<Material>();
		player.traverse((o) => {
			const m = (o as Mesh).material;
			if (!m) return;
			for (const one of Array.isArray(m) ? m : [m]) found.add(one);
		});
		return [...found];
	}
}
