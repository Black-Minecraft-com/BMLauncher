import { BoxGeometry, Color, Group, InstancedMesh, Matrix4, MeshLambertMaterial, Vector3 } from 'three';
import { meadow } from '../meadow.ts';
import { Stand, type View } from '../stand.ts';
import type { Built } from './shape.ts';

const SIZE = 46;
const STONE = [0x8f949f, 0x9ba0ab, 0x858a95].map((hex) => new Color(hex));
const NOW = [0xec7fab, 0xf497bd].map((hex) => new Color(hex));
const VIEW: View = { yaw: -0.62, pitch: 0.42, far: 136, at: new Vector3(0, 13, 0) };

function lawn(): Group {
	const land = meadow(56, 10);
	land.remove(...land.children.slice(1));
	return land;
}

export class RoundScene extends Stand {
	#body = new Group();
	#blocks: InstancedMesh | null = null;
	#spots: { x: number; y: number; z: number }[] = [];

	constructor(canvas: HTMLCanvasElement, still: boolean) {
		super(canvas, still, VIEW, lawn());
		this.scene.add(this.#body);
	}

	home() {
		this.face(VIEW);
	}

	raise({ wide, layers }: Built) {
		if (this.#blocks) {
			this.#body.remove(this.#blocks);
			this.#blocks.geometry.dispose();
			(this.#blocks.material as MeshLambertMaterial).dispose();
			this.#blocks.dispose();
		}
		this.#spots = layers.flatMap((layer, y) => [...layer].flatMap((on, i) => (on ? [{ x: i % wide, y, z: Math.floor(i / wide) }] : [])));
		const blocks = new InstancedMesh(new BoxGeometry(1, 1, 1), new MeshLambertMaterial(), this.#spots.length);
		const place = new Matrix4();
		this.#spots.forEach(({ x, y, z }, i) => blocks.setMatrixAt(i, place.makeTranslation(x - (wide - 1) / 2, y + 0.5, z - (wide - 1) / 2)));
		blocks.frustumCulled = false;
		this.#blocks = blocks;
		this.#body.add(blocks);
		this.#body.scale.setScalar(SIZE / Math.max(wide, layers.length * 1.25));
		this.#body.position.y = 0.05;
	}

	mark(layer: number) {
		const blocks = this.#blocks;
		if (!blocks) return;
		this.#spots.forEach(({ x, y, z }, i) => blocks.setColorAt(i, y === layer ? NOW[(x + z) % 2] : STONE[(x * 7 + y * 5 + z * 3) % 3]));
		if (blocks.instanceColor) blocks.instanceColor.needsUpdate = true;
	}
}
