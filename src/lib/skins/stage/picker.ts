import type { SkinViewer } from 'skinview3d';
import { Plane, Raycaster, Vector2, Vector3, type Intersection, type Object3D } from 'three';
import type { HitPart } from '../life';

type Point = { clientX: number; clientY: number };

const PARTS: readonly string[] = ['head', 'body', 'rightArm', 'leftArm', 'rightLeg', 'leftLeg'];

function partOf(obj: Object3D | null): HitPart | null {
	let o: Object3D | null = obj;
	while (o) {
		if (PARTS.includes(o.name)) return o.name as HitPart;
		if (o.name === 'cape' || o.name === 'elytra') return 'body';
		o = o.parent;
	}
	return null;
}

export class StagePicker {
	#viewer: SkinViewer;
	#canvas: HTMLCanvasElement;
	#raycaster = new Raycaster();
	#floor = new Plane(new Vector3(0, 0, 1), 0);
	#hitPoint = new Vector3();

	constructor(viewer: SkinViewer, canvas: HTMLCanvasElement) {
		this.#viewer = viewer;
		this.#canvas = canvas;
	}

	contains(p: Point): boolean {
		const rect = this.#canvas.getBoundingClientRect();
		return p.clientX >= rect.left && p.clientX <= rect.right && p.clientY >= rect.top && p.clientY <= rect.bottom;
	}

	hit(p: Point): Intersection | undefined {
		this.#aim(p);
		return this.#raycaster.intersectObject(this.#viewer.playerObject, true).find((h) => h.object.visible);
	}

	part(p: Point): HitPart | null {
		const hit = this.hit(p);
		return hit ? partOf(hit.object) : null;
	}

	worldY(p: Point): number | null {
		this.#aim(p);
		return this.#raycaster.ray.intersectPlane(this.#floor, this.#hitPoint) ? this.#hitPoint.y : null;
	}

	#aim(p: Point) {
		const rect = this.#canvas.getBoundingClientRect();
		const ndc = new Vector2(((p.clientX - rect.left) / rect.width) * 2 - 1, -((p.clientY - rect.top) / rect.height) * 2 + 1);
		this.#raycaster.setFromCamera(ndc, this.#viewer.camera);
	}
}
