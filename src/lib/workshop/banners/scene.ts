import { CanvasTexture, Group, Mesh, MeshLambertMaterial, NearestFilter, SRGBColorSpace, Vector3, type BufferAttribute } from 'three';
import { copied, Stand, type View } from '../stand.ts';
import type { Target } from './command.ts';
import type { Design } from './design.ts';
import { paintSheet, type Cloths } from './pictures.ts';
import { cutBox } from './shapes.ts';

const FLAG_HIGH = 40;
const VIEWS: Record<Target, View> = {
	banner: { yaw: -0.36, pitch: 0.13, far: 112, at: new Vector3(3, 20.5, 0) },
	shield: { yaw: -0.2, pitch: 0.1, far: 66, at: new Vector3(19, 13.5, 8) }
};

function skinned(): { canvas: HTMLCanvasElement; texture: CanvasTexture; material: MeshLambertMaterial } {
	const canvas = document.createElement('canvas');
	canvas.width = canvas.height = 64;
	const texture = new CanvasTexture(canvas);
	texture.colorSpace = SRGBColorSpace;
	texture.magFilter = texture.minFilter = NearestFilter;
	texture.generateMipmaps = false;
	return { canvas, texture, material: new MeshLambertMaterial({ map: texture }) };
}

export class BannerScene extends Stand {
	#flagSkin = skinned();
	#shieldSkin = skinned();
	#flag: Mesh;
	#rest: Float32Array;
	#banner = new Group();
	#shield = new Group();
	#time = 0;
	#gust = 0;

	constructor(canvas: HTMLCanvasElement, still: boolean) {
		super(canvas, still, VIEWS.banner);

		const wood = this.#flagSkin.material;
		const pole = new Mesh(cutBox({ u: 44, v: 0, w: 2, h: 42, d: 2 }), wood);
		pole.position.y = 21;
		const bar = new Mesh(cutBox({ u: 0, v: 42, w: 20, h: 2, d: 2 }), wood);
		bar.position.y = 43;
		this.#flag = new Mesh(cutBox({ u: 0, v: 0, w: 20, h: FLAG_HIGH, d: 1 }, [5, 20]), wood);
		this.#flag.position.set(0, 44 - FLAG_HIGH / 2, 1.6);
		this.#rest = Float32Array.from((this.#flag.geometry.getAttribute('position') as BufferAttribute).array);
		this.#banner.add(pole, bar, this.#flag);
		this.#banner.position.set(-5, 0, -2);

		const plate = new Mesh(cutBox({ u: 0, v: 0, w: 12, h: 22, d: 1 }), this.#shieldSkin.material);
		const handle = new Mesh(cutBox({ u: 26, v: 0, w: 2, h: 6, d: 6 }), this.#shieldSkin.material);
		handle.position.z = -3.5;
		this.#shield.add(plate, handle);
		this.#shield.position.set(19, 13.5, 8);
		this.#shield.rotation.set(-0.06, -0.32, -0.05);
		this.#banner.visible = this.#shield.visible = false;

		this.scene.add(this.#banner, this.#shield);
	}

	dress(cloths: Cloths, design: Design) {
		paintSheet(this.#flagSkin.canvas, cloths.banner, design);
		this.#flagSkin.texture.needsUpdate = true;
		this.#banner.visible = true;
		this.#shield.visible = !!cloths.shield;
		if (!cloths.shield) return;
		paintSheet(this.#shieldSkin.canvas, cloths.shield, design);
		this.#shieldSkin.texture.needsUpdate = true;
	}

	gust() {
		this.#gust = 1;
	}

	look(target: Target) {
		this.face(VIEWS[target]);
	}

	shot(target: Target, side: number): string {
		const { width, height } = this.renderer.domElement;
		const ratio = this.renderer.getPixelRatio();
		const kept = this.view;
		this.view = copied(VIEWS[target]);
		this.#banner.visible = target === 'banner';
		this.renderer.setPixelRatio(1);
		this.renderer.setSize(side, side, false);
		this.eye.aspect = 1;
		this.eye.updateProjectionMatrix();
		this.render();
		const url = this.renderer.domElement.toDataURL('image/png');
		this.view = kept;
		this.#banner.visible = true;
		this.renderer.setPixelRatio(ratio);
		this.resize(width / ratio, height / ratio);
		return url;
	}

	protected override move(step: number) {
		if (!this.still) this.#time += step * (1 + this.#gust);
		this.#gust = Math.max(0, this.#gust - step * 0.8);
		this.#wave();
	}

	#wave() {
		const points = this.#flag.geometry.getAttribute('position') as BufferAttribute;
		const force = 1 + this.#gust * 1.6;
		for (let i = 0; i < points.count; i++) {
			const x = this.#rest[i * 3];
			const y = this.#rest[i * 3 + 1];
			const down = (FLAG_HIGH / 2 - y) / FLAG_HIGH;
			const sway = Math.sin(this.#time * 1.9 - down * 4.6 + x * 0.11) * 1.7 + Math.sin(this.#time * 1.1 + x * 0.2) * 0.6;
			points.setZ(i, this.#rest[i * 3 + 2] + down * (2 * force + sway * force));
		}
		points.needsUpdate = true;
		this.#flag.geometry.computeVertexNormals();
	}
}
