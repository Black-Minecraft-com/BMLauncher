import { BoxGeometry, CanvasTexture, Group, Mesh, MeshBasicMaterial, MeshLambertMaterial, NearestFilter, PCFShadowMap, RepeatWrapping, SRGBColorSpace, Texture, Vector3, type BufferGeometry } from 'three';
import { dice, meadow } from '../meadow.ts';
import { Stand, type View } from '../stand.ts';
import type { DecorKit, Painting } from './api.ts';
import { loaded, sheet } from './canvas.ts';
import { dollModel } from './doll.ts';
import { grove, Petals, WALL } from './sakura.ts';
import { bitsShape, flatShape } from './shapes.ts';

const BLOCK = 16;
const LAND = 144;
const PAINTING_Z = WALL.at + WALL.deep / 2 + 0.55;
const POST = new Vector3(50, 0, 26);
const TOTEM_BIG = 1.5;
const TOTEM_HIGH = BLOCK + 8 * TOTEM_BIG + 3;
const LOWEST = 36;
const POP = 1.7;
const SPARKS = 46;
const SPARK_COLORS = ['#f7e35a', '#b6e34b', '#5fc24a', '#fff6b0'];

export type Target = 'totem' | 'painting';
type Spark = { mesh: Mesh; speed: Vector3 };

const SUN_AT = new Vector3(0, 45, 0);
const SUN = new Vector3(-150, 175, 105);
const totemView = (): View => ({ yaw: -0.32, pitch: 0.1, far: 80, at: new Vector3(POST.x, TOTEM_HIGH - 2, POST.z) });
const middleOf = ({ high }: Painting) => Math.max(LOWEST, high * 8 + 11);
const paintingView = (one: Painting): View => ({ yaw: 0.26, pitch: 0.06, far: 60 + Math.max(one.wide, one.high * 0.95) * 25, at: new Vector3(0, middleOf(one), PAINTING_Z) });

function crisp(image: HTMLCanvasElement | HTMLImageElement, wide = 1, high = 1): Texture {
	const out = image instanceof HTMLCanvasElement ? new CanvasTexture(image) : new Texture(image);
	out.colorSpace = SRGBColorSpace;
	out.magFilter = NearestFilter;
	out.minFilter = image.width > 64 ? out.minFilter : NearestFilter;
	out.wrapS = out.wrapT = RepeatWrapping;
	out.repeat.set(wide, high);
	out.needsUpdate = true;
	return out;
}

export class DecorScene extends Stand {
	#room = new Group();
	#totem = new Mesh<BufferGeometry, MeshLambertMaterial>(undefined, new MeshLambertMaterial({ alphaTest: 0.1 }));
	#front = new MeshLambertMaterial();
	#rim = new MeshLambertMaterial({ color: '#8a6a44' });
	#painting = new Mesh<BufferGeometry, MeshLambertMaterial[]>(undefined, [this.#rim, this.#rim, this.#rim, this.#rim, this.#front, this.#rim]);
	#one: Painting | null = null;
	#target: Target = 'totem';
	#petals = new Petals(LAND);
	#sparks: Spark[] = [];
	#time = 0;
	#pop = 0;
	#swing = 0;
	#roll = dice(29);

	constructor(canvas: HTMLCanvasElement, still: boolean) {
		super(canvas, still, totemView(), meadow(LAND, 10));
		this.#totem.position.copy(POST).setY(TOTEM_HIGH);
		this.#totem.scale.setScalar(TOTEM_BIG);
		this.#totem.visible = this.#painting.visible = false;
		this.#painting.position.z = PAINTING_Z;
		this.scene.add(this.#room, this.#petals.group, this.#totem, this.#painting);
		this.#shine();
	}

	#shine() {
		this.renderer.shadowMap.enabled = true;
		this.renderer.shadowMap.type = PCFShadowMap;
		const { sun } = this;
		this.air.intensity = 1.45;
		sun.intensity = 3.5;
		sun.position.copy(SUN);
		sun.target.position.copy(SUN_AT);
		sun.castShadow = true;
		sun.shadow.mapSize.set(2048, 2048);
		sun.shadow.normalBias = 0.25;
		sun.shadow.radius = 2;
		Object.assign(sun.shadow.camera, { left: -110, right: 110, top: 90, bottom: -90, near: 10, far: 420 });
		this.scene.add(sun.target);
		this.scene.traverse((o) => {
			if (o instanceof Mesh && o.material !== null && !(o.material instanceof MeshBasicMaterial)) o.castShadow = o.receiveShadow = true;
		});
	}

	#clear(room: Group) {
		room.traverse((o) => {
			if (!(o instanceof Mesh)) return;
			o.geometry.dispose();
			for (const m of [o.material].flat() as MeshLambertMaterial[]) {
				m.map?.dispose();
				m.dispose();
			}
		});
		room.clear();
	}

	async furnish(kit: DecorKit) {
		const [grown, back] = await Promise.all([grove(kit.room, POST, LAND), kit.room['painting/back'] ? loaded(kit.room['painting/back']) : null]);
		this.#clear(this.#room);
		this.#room.add(grown);
		if (back) {
			this.#rim.map?.dispose();
			this.#rim.map = crisp(back);
			this.#rim.color.set('#ffffff');
			this.#rim.needsUpdate = true;
		}
	}

	#wear(shape: BufferGeometry, image: HTMLCanvasElement) {
		this.#totem.geometry.dispose();
		this.#totem.geometry = shape;
		this.#totem.material.map?.dispose();
		this.#totem.material.map = crisp(image);
		this.#totem.material.needsUpdate = true;
		this.#totem.visible = true;
	}

	doll(skin: HTMLCanvasElement, slim: boolean) {
		this.#wear(bitsShape(dollModel(slim).elements), skin);
	}

	flat(image: HTMLCanvasElement | HTMLImageElement) {
		const { canvas, pen } = sheet(image.width, image.height);
		pen.drawImage(image, 0, 0);
		this.#wear(flatShape(pen.getImageData(0, 0, canvas.width, canvas.height)), canvas);
	}

	hang(one: Painting, image: HTMLCanvasElement | HTMLImageElement) {
		if (one.id !== this.#one?.id) {
			this.#painting.geometry.dispose();
			this.#painting.geometry = new BoxGeometry(one.wide * BLOCK, one.high * BLOCK, 1);
			this.#painting.position.y = middleOf(one);
			this.#one = one;
			this.#swing = 1;
		}
		this.#front.map?.dispose();
		this.#front.map = crisp(image);
		this.#front.needsUpdate = true;
		this.#painting.visible = true;
	}

	look(target: Target, one: Painting | null = this.#one) {
		this.#target = target;
		this.face(target === 'painting' && one ? paintingView(one) : totemView());
	}

	home() {
		this.look(this.#target);
	}

	pop() {
		if (this.still || this.#target !== 'totem' || !this.#totem.visible || this.#pop > 0) return;
		this.#pop = POP;
		for (let i = 0; i < SPARKS; i++) {
			const size = 0.7 + this.#roll() * 0.9;
			const mesh = new Mesh(new BoxGeometry(size, size, size), new MeshBasicMaterial({ color: SPARK_COLORS[i % SPARK_COLORS.length] }));
			mesh.position.copy(this.#totem.position);
			const turn = this.#roll() * Math.PI * 2;
			const push = 8 + this.#roll() * 20;
			this.#sparks.push({ mesh, speed: new Vector3(Math.cos(turn) * push, 8 + this.#roll() * 26, Math.sin(turn) * push) });
			this.scene.add(mesh);
		}
	}

	#fly(step: number) {
		for (const { mesh, speed } of this.#sparks) {
			speed.y -= 38 * step;
			mesh.position.addScaledVector(speed, step);
			mesh.scale.setScalar(Math.min(1, this.#pop * 1.6));
		}
		if (this.#pop > 0) return;
		for (const { mesh } of this.#sparks) {
			this.scene.remove(mesh);
			mesh.geometry.dispose();
			(mesh.material as MeshBasicMaterial).dispose();
		}
		this.#sparks = [];
	}

	protected override move(step: number) {
		if (this.still) return;
		this.#time += step;
		this.#petals.move(step);
		this.#pop = Math.max(0, this.#pop - step);
		this.#swing = Math.max(0, this.#swing - step * 1.5);
		const done = 1 - this.#pop / POP;
		const eased = 1 - (1 - done) ** 3;
		const jump = Math.sin(done * Math.PI);
		this.#totem.rotation.y = this.#pop > 0 ? eased * Math.PI * 4 : 0;
		this.#totem.position.y = TOTEM_HIGH + Math.sin(this.#time * 1.7) * 0.8 + (this.#pop > 0 ? jump * 6 : 0);
		this.#totem.scale.setScalar(TOTEM_BIG * (this.#pop > 0 ? 1 + jump * 0.25 : 1));
		this.#painting.rotation.z = Math.sin(this.#swing * 11) * this.#swing * 0.05;
		if (this.#sparks.length) this.#fly(step);
	}
}
