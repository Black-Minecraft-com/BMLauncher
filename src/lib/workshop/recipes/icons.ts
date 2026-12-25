import { AmbientLight, DirectionalLight, Mesh, OrthographicCamera, Scene, WebGLRenderer } from 'three';
import type { Thing } from './api.ts';
import { posed, type Solids } from './solid.ts';

const SIDE = 96;
const BUDGET = 7;

export class Icons {
	#renderer: WebGLRenderer | null = null;
	#scene = new Scene();
	#eye = new OrthographicCamera(-8, 8, 8, -8, 1, 200);
	#ready = new Map<string, string>();
	#asked = new Map<string, Promise<string>>();
	#queue: (() => Promise<void>)[] = [];
	#busy = false;
	#gone = false;

	constructor(
		readonly solids: Solids,
		readonly things: { get(id: string): Thing | undefined }
	) {
		const sun = new DirectionalLight(0xffffff, 3.07);
		sun.position.set(-0.202, 0.516, 0.806);
		this.#scene.add(new AmbientLight(0xffffff, 0.47), sun);
		this.#eye.position.z = 100;
	}

	now(id: string): string | null {
		return this.#ready.get(id) ?? null;
	}

	of(id: string): Promise<string> {
		const known = this.#asked.get(id);
		if (known) return known;
		const made = new Promise<string>((resolve) => {
			this.#queue.push(async () => {
				const src = await this.#draw(id).catch(() => '');
				this.#ready.set(id, src);
				resolve(src);
			});
		});
		this.#asked.set(id, made);
		void this.#run();
		return made;
	}

	async #run() {
		if (this.#busy) return;
		this.#busy = true;
		let since = performance.now();
		while (this.#queue.length && !this.#gone) {
			await this.#queue.shift()!();
			if (performance.now() - since < BUDGET) continue;
			await new Promise((next) => setTimeout(next));
			since = performance.now();
		}
		this.#busy = false;
	}

	async #draw(id: string): Promise<string> {
		const thing = this.things.get(id);
		if (!thing) return '';
		const [first] = thing.parts;
		if (thing.parts.length === 1 && first.kind === 'flat') return (await this.solids.flat(thing, first))?.toDataURL() ?? '';
		const { model, gui } = await this.solids.build(thing);
		if (this.#gone) return '';
		if (!this.#renderer) {
			this.#renderer = new WebGLRenderer({ alpha: true, antialias: true, preserveDrawingBuffer: true });
			this.#renderer.setSize(SIDE, SIDE, false);
			this.#renderer.setClearColor(0x000000, 0);
		}
		model.applyMatrix4(posed(gui));
		this.#scene.add(model);
		this.#renderer.render(this.#scene, this.#eye);
		this.#scene.remove(model);
		model.traverse((o) => o instanceof Mesh && o.geometry.dispose());
		return this.#renderer.domElement.toDataURL();
	}

	dispose() {
		this.#gone = true;
		this.#queue = [];
		this.#renderer?.dispose();
		this.#renderer?.forceContextLoss();
	}
}
