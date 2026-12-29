import { Vector3 } from 'three';
import type { PlayerObject } from 'skinview3d';
import { Hang, type Tug } from './hang.ts';
import { Drape, weave } from './weave.ts';

const TAU = Math.PI * 2;

export class CapeCloth {
	tug: Tug | null = null;
	#cape: PlayerObject['cape'] | null = null;
	#drape: Drape | null = null;
	#hang = new Hang();
	#down = new Vector3();
	#yaw = 0;
	#height = 0;
	#spin = 0;
	#rise = 0;

	apply(player: PlayerObject, delta: number) {
		const cape = player.cape;
		if (!cape.visible || !cape.map) return;
		const yaw = player.rotation.y + (player.parent?.rotation.y ?? 0);
		if (this.#cape !== cape) this.#dress(player, yaw);
		if (delta > 0) this.#feel(player, yaw, Math.min(delta, 0.1));
		this.#down.set(0, -1, 0).applyQuaternion(cape.quaternion);
		this.#hang.advance(delta, {
			root: Math.atan2(-this.#down.z, -this.#down.y),
			lean: player.rotation.x,
			rise: this.#rise,
			spin: this.#spin,
			tug: this.tug
		});
		this.#drape?.shape(this.#hang);
	}

	#dress(player: PlayerObject, yaw: number) {
		const mesh = player.cape.cape;
		const stiff = mesh.geometry;
		const cloth = weave(stiff);
		mesh.geometry = cloth as typeof mesh.geometry;
		stiff.dispose();
		this.#cape = player.cape;
		this.#drape = new Drape(cloth);
		this.#yaw = yaw;
		this.#height = player.position.y;
	}

	#feel(player: PlayerObject, yaw: number, dt: number) {
		const turned = yaw - this.#yaw;
		const spin = (turned - Math.round(turned / TAU) * TAU) / dt;
		const rise = (player.position.y - this.#height) / dt;
		const ease = 1 - Math.exp(-dt * 14);
		this.#spin += (Math.max(-12, Math.min(12, spin)) - this.#spin) * ease;
		this.#rise += (Math.max(-60, Math.min(60, rise)) - this.#rise) * ease;
		this.#yaw = yaw;
		this.#height = player.position.y;
	}
}
