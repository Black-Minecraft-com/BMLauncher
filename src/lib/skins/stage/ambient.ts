import type { SkinViewer } from 'skinview3d';
import { Quaternion, Vector3 } from 'three';
import type { Activity } from '../life';
import type { StageEffects } from './effects.svelte.ts';

export class AmbientEffects {
	#effects: StageEffects;
	#timer: ReturnType<typeof setInterval> | null = null;
	#up = new Vector3();
	#turn = new Quaternion();

	constructor(effects: StageEffects) {
		this.#effects = effects;
	}

	start(kind: Activity, box: HTMLElement, viewer: () => SkinViewer | null) {
		if (kind === 'fly') this.#takeOff(box.getBoundingClientRect());
		this.#timer = setInterval(
			() => {
				const r = box.getBoundingClientRect();
				const head = this.#headDir(viewer());
				if (kind === 'swim') this.#bubble(r, head);
				else this.#wind(r, head);
			},
			kind === 'swim' ? 260 : 170
		);
	}

	stop() {
		if (this.#timer) clearInterval(this.#timer);
		this.#timer = null;
	}

	#headDir(viewer: SkinViewer | null): [number, number, number] {
		if (!viewer) return [-1, 0, 1];
		viewer.playerObject.getWorldQuaternion(this.#turn);
		const up = this.#up.set(0, 1, 0).applyQuaternion(this.#turn);
		const flat = Math.hypot(up.x, up.y);
		if (flat < 0.001) return [0, 0, 0];
		return [up.x / flat, up.y / flat, flat];
	}

	#takeOff(r: DOMRect) {
		this.#effects.add(
			Array.from({ length: 14 }, (_, i) => {
				const a = (i / 14) * Math.PI * 2;
				return { x: r.width / 2, y: r.height * 0.42, kind: 'spark' as const, dx: Math.cos(a) * 60, dy: Math.sin(a) * 40 - 20, hue: 190 + Math.random() * 60 };
			}),
			700
		);
	}

	#bubble(r: DOMRect, [hx, hy]: [number, number, number]) {
		this.#effects.add(
			[
				{
					x: r.width * (0.5 + hx * 0.12 + (Math.random() - 0.5) * 0.3),
					y: r.height * (0.45 - hy * 0.1 + (Math.random() - 0.5) * 0.2),
					kind: 'bubble',
					dx: -hx * (40 + Math.random() * 40) + (Math.random() - 0.5) * 16,
					hue: 6 + Math.random() * 8
				}
			],
			2200
		);
	}

	#wind(r: DOMRect, [hx, hy, flat]: [number, number, number]) {
		const len = 20 + Math.random() * 30 + flat * 40;
		const across = (Math.random() - 0.5) * 0.8;
		const reach = Math.min(r.width, r.height) * (0.6 + Math.random() * 0.3) * (0.25 + 0.75 * flat);
		this.#effects.add(
			[
				{
					x: r.width * (0.5 + hx * 0.35 - hy * across * 0.6),
					y: r.height * (0.45 - hy * 0.35 - hx * across * 0.6),
					kind: 'wind',
					dx: -hx * reach,
					dy: hy * reach,
					rot: Math.atan2(-hy, hx),
					hue: len
				}
			],
			900
		);
	}
}
