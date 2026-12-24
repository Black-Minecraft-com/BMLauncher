import type { SkinViewer } from 'skinview3d';
import type { Vector3 } from 'three';
import type { Variant } from '../api';
import type { Life } from '../life';
import type { StagePicker } from './picker';

const POSES = ['shyLow', 'shyGirl', 'shyBack'];
const POSE_MS = 3400;
const HOLD_MS = 180;
const CHECK_MS = 80;
const MIN_ZOOM = 1.5;

function zoneAt(p: Vector3, variant: Variant): string | null {
	if (p.z < 0 && Math.abs(p.x) < 4.5 && p.y > -8 && p.y < -1) return 'shyBack';
	if (p.z > 0 && Math.abs(p.x) < 4.5) {
		const slim = variant === 'slim';
		if (p.y > -7.5 && p.y < -1.5) return slim ? 'shyGirl' : 'shyLow';
		if (slim && p.y > 2.5 && p.y < 8) return 'shyGirl';
	}
	return null;
}

export class ShyWatcher {
	readonly pointer = { clientX: 0, clientY: 0, has: false };
	#onshy: (pose: string) => void;
	#at = 0;
	#zone: string | null = null;
	#since = 0;
	#checked = 0;

	constructor(onshy: (pose: string) => void) {
		this.#onshy = onshy;
	}

	point(e: PointerEvent) {
		this.pointer.clientX = e.clientX;
		this.pointer.clientY = e.clientY;
		this.pointer.has = true;
	}

	settle(life: Life | null) {
		if (performance.now() - this.#at > POSE_MS) life?.settle(POSES);
	}

	check(ts: number, viewer: SkinViewer, picker: StagePicker, life: Life | null, variant: Variant, zoom: number, blocked: boolean) {
		if (ts - this.#checked <= CHECK_MS) return;
		this.#checked = ts;
		if (blocked || zoom < MIN_ZOOM || !this.pointer.has || !picker.contains(this.pointer)) {
			if (this.#zone) this.settle(life);
			this.#zone = null;
			return;
		}
		const hit = picker.hit(this.pointer);
		const zone = hit ? zoneAt(viewer.playerObject.worldToLocal(hit.point.clone()), variant) : null;
		const now = performance.now();
		if (zone !== this.#zone) {
			if (!zone) this.settle(life);
			this.#zone = zone;
			this.#since = now;
			return;
		}
		if (zone && now - this.#since > HOLD_MS && now - this.#at > POSE_MS) {
			this.#at = now;
			this.#zone = null;
			this.#onshy(zone);
		}
	}
}
