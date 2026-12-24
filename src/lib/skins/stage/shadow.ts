import type { SkinViewer } from 'skinview3d';
import { Vector3 } from 'three';

export class StageShadow {
	#el: HTMLElement;
	#box: HTMLElement;
	#foot = new Vector3();
	#footTop = new Vector3();
	#seen = 0;

	constructor(el: HTMLElement, box: HTMLElement) {
		this.#el = el;
		this.#box = box;
	}

	place(viewer: SkinViewer, dt: number, hidden: boolean) {
		const w = this.#box.clientWidth;
		const h = this.#box.clientHeight;
		const foot = this.#foot;
		const footTop = this.#footTop;
		viewer.playerWrapper.updateMatrixWorld(true);
		viewer.camera.updateMatrixWorld();
		foot.set(0, -16, 0);
		viewer.playerWrapper.localToWorld(foot);
		footTop.copy(foot);
		footTop.y += 14;
		foot.project(viewer.camera);
		footTop.project(viewer.camera);
		const x = ((foot.x + 1) / 2) * w;
		const y = ((1 - foot.y) / 2) * h;
		const size = Math.abs(footTop.y - foot.y) * 0.5 * h;
		const away = Math.min(1, Math.max(0, viewer.playerObject.position.y) / 18);
		const want = hidden ? 0 : 1 - away * 0.7;
		this.#seen += (want - this.#seen) * (1 - Math.pow(0.002, dt));
		const wide = size * (1 - away * 0.35);
		const { style } = this.#el;
		style.transform = `translate(${x - wide / 2}px, ${y - wide * 0.11}px)`;
		style.width = `${wide}px`;
		style.height = `${wide * 0.22}px`;
		style.opacity = String(this.#seen);
	}
}
