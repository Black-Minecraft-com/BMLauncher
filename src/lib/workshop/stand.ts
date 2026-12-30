import { AmbientLight, DirectionalLight, Mesh, PerspectiveCamera, Scene, Vector3, WebGLRenderer, type Object3D } from 'three';
import { isResting } from '../ui/rest.ts';
import { meadow } from './meadow.ts';

export type View = { yaw: number; pitch: number; far: number; at: Vector3 };

const FOV = 32;
const NEAR = 40;
const FAR = 190;
const MOST_RATIO = 2;

export const copied = (view: View): View => ({ ...view, at: view.at.clone() });

export abstract class Stand {
	protected readonly renderer: WebGLRenderer;
	protected readonly scene = new Scene();
	protected readonly sun = new DirectionalLight(0xffffff, 1.7);
	protected readonly air = new AmbientLight(0xffffff, 1.9);
	protected readonly eye = new PerspectiveCamera(FOV, 1, 1, 600);
	protected view: View;
	protected near = NEAR;
	protected far = FAR;
	#goal: View;
	#raf = 0;
	#last = 0;

	constructor(
		canvas: HTMLCanvasElement,
		protected readonly still: boolean,
		view: View,
		land: Object3D = meadow(56, 10)
	) {
		this.view = copied(view);
		this.#goal = copied(view);
		this.renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true });
		this.renderer.setClearColor(0x000000, 0);
		this.sun.position.set(-0.5, 0.9, 1.3);
		this.scene.add(land, this.air, this.sun);
		this.#raf = requestAnimationFrame(this.#tick);
	}

	protected move(_step: number): void {}

	face(view: View) {
		this.#goal = copied(view);
		this.view.yaw -= Math.round((this.view.yaw - view.yaw) / (Math.PI * 2)) * Math.PI * 2;
	}

	turn(dx: number, dy: number) {
		this.#goal.yaw -= dx * 0.009;
		this.#goal.pitch = Math.max(-0.05, Math.min(1.1, this.#goal.pitch + dy * 0.007));
	}

	zoom(steps: number) {
		this.#goal.far = Math.max(this.near, Math.min(this.far, this.#goal.far * 1.1 ** steps));
	}

	resize(width: number, height: number) {
		if (width <= 0 || height <= 0) return;
		this.renderer.setPixelRatio(Math.min(MOST_RATIO, window.devicePixelRatio || 1));
		this.renderer.setSize(width, height, false);
		this.eye.aspect = width / height;
		this.eye.updateProjectionMatrix();
		this.render();
	}

	dispose() {
		cancelAnimationFrame(this.#raf);
		this.scene.traverse((o: Object3D) => {
			if (!(o instanceof Mesh)) return;
			o.geometry.dispose();
			for (const m of [o.material].flat()) {
				m.map?.dispose();
				m.dispose();
			}
		});
		this.renderer.dispose();
		this.renderer.forceContextLoss();
	}

	protected render() {
		const { yaw, pitch, far, at } = this.view;
		const fit = far * Math.max(1, 0.86 / this.eye.aspect);
		this.eye.position.set(at.x + Math.sin(yaw) * Math.cos(pitch) * fit, at.y + Math.sin(pitch) * fit, at.z + Math.cos(yaw) * Math.cos(pitch) * fit);
		this.eye.lookAt(at);
		this.renderer.render(this.scene, this.eye);
	}

	#drawn = false;

	#tick = (now: number) => {
		this.#raf = requestAnimationFrame(this.#tick);
		const step = Math.min(0.05, (now - this.#last) / 1000);
		this.#last = now;
		if (this.#drawn && isResting()) return;
		this.#drawn = true;
		const ease = 1 - Math.exp(-step * 9);
		for (const key of ['yaw', 'pitch', 'far'] as const) this.view[key] += (this.#goal[key] - this.view[key]) * ease;
		this.view.at.lerp(this.#goal.at, ease);
		this.move(step);
		this.render();
	};
}
