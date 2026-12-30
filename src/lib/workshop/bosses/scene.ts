import { PlayerObject } from 'skinview3d';
import { BoxGeometry, DoubleSide, FrontSide, Group, Matrix4, Mesh, MeshBasicMaterial, MeshLambertMaterial, RepeatWrapping, Vector3, type Object3D, type Texture } from 'three';
import type { Variant } from '../../skins/api.ts';
import type { GearKit, GearThing } from '../gear/api.ts';
import { samePiece, SLOTS, type Kit, type Piece, type Slot } from '../gear/design.ts';
import { Dresser } from '../gear/dresser.ts';
import { square } from '../gear/scene.ts';
import { crisp } from '../gear/shine.ts';
import { snug, type Limb } from '../gear/tailor.ts';
import { dice, picture } from '../meadow.ts';
import { geometryOf } from '../recipes/shape.ts';
import type { Solids } from '../recipes/solid.ts';
import { Stand, type View } from '../stand.ts';
import type { Skin } from './api.ts';
import { coatQuads, partQuads } from './body.ts';
import { mobOf } from './mobs.ts';
import { shapeOf, type Part } from './shapes.ts';

const FEET = 24;
const PLAYER = 0.9375;
const PLAYER_TALL = 30;
const PIXELS = 16;
const PLAIN = new Matrix4();
const GRASS = ['#5f9b45', '#69a84c', '#73b454', '#568e3f'];
const SOIL = ['#6d4a36', '#7a543d', '#5f402f', '#845d45'];
const TILE = 64;
const DEEP = 10;
const LIMBS: Record<Limb, string> = { head: 'head', body: 'body', rightArm: 'right_arm', leftArm: 'left_arm', rightLeg: 'right_leg', leftLeg: 'left_leg' };
const HOME: View = { yaw: 0.35, pitch: 0.1, far: 120, at: new Vector3(0, 24, 0) };

type Shelf = { get(id: string): GearThing | undefined };
type Look = { id: string; skin: Skin };

const canvasOf = async (src: string): Promise<HTMLCanvasElement> => {
	const image = new Image();
	image.src = src;
	await image.decode();
	const canvas = document.createElement('canvas');
	canvas.width = image.naturalWidth;
	canvas.height = image.naturalHeight;
	canvas.getContext('2d', { willReadFrequently: true })!.drawImage(image, 0, 0);
	return canvas;
};

function ground(): { land: Group; stretch: (side: number) => void } {
	const roll = dice(11);
	const any = (list: string[]) => list[Math.floor(roll() * list.length)];
	const top = picture(TILE, TILE, () => any(GRASS));
	const fringe = Array.from({ length: TILE }, () => 1 + Math.floor(roll() * 2.4));
	const wall = picture(TILE, DEEP / 2, (x, y) => (y < fringe[x] ? any(GRASS) : any(SOIL)));
	for (const t of [top, wall]) t.wrapS = t.wrapT = RepeatWrapping;
	const sides = new MeshLambertMaterial({ map: wall });
	const slab = new Mesh(new BoxGeometry(1, DEEP, 1), [sides, sides, new MeshLambertMaterial({ map: top }), new MeshLambertMaterial({ color: SOIL[2] }), sides, sides]);
	slab.position.y = -DEEP / 2;
	const land = new Group();
	land.add(slab);
	const stretch = (side: number) => {
		slab.scale.set(side, 1, side);
		top.repeat.set(side / 2 / TILE, side / 2 / TILE);
		wall.repeat.set(side / 2 / TILE, 1);
	};
	return { land, stretch };
}

export class BossScene extends Stand {
	#stretch: (side: number) => void;
	#player = new PlayerObject();
	#skin: Texture | null = null;
	#stand = new Group();
	#body: Group | null = null;
	#parts = new Map<string, Group>();
	#rest = new Map<string, [number, number, number]>();
	#mob = mobOf('');
	#ask = 0;
	#worn = {} as Kit;
	#asks = Object.fromEntries(SLOTS.map((slot) => [slot, 0])) as Record<Slot, number>;
	#added = Object.fromEntries(SLOTS.map((slot) => [slot, []])) as unknown as Record<Slot, Object3D[]>;
	#dresser = new Dresser();
	#ready: Promise<void> = Promise.resolve();
	#things: Shelf = new Map();
	#size = 1;
	#shown = 0;
	#age = 0;

	constructor(canvas: HTMLCanvasElement, still: boolean) {
		const { land, stretch } = ground();
		super(canvas, still, HOME, land);
		this.#stretch = stretch;
		this.eye.near = 4;
		this.eye.far = 6000;
		const { skin, cape, ears, elytra } = this.#player;
		skin.visible = cape.visible = ears.visible = elytra.visible = false;
		this.#player.scale.setScalar(PLAYER);
		this.#player.position.y = 16 * PLAYER;
		this.scene.add(this.#player, this.#stand);
		this.grow(1);
	}

	async dress(url: string, variant: Variant) {
		const image = new Image();
		image.crossOrigin = 'anonymous';
		image.src = url;
		await image.decode();
		const { skin } = this.#player;
		this.#skin?.dispose();
		this.#skin = crisp(square(image), true);
		skin.map = this.#skin;
		skin.modelType = variant === 'slim' ? 'slim' : 'default';
		skin.visible = true;
	}

	use(kit: GearKit, solids: Solids, things: Shelf) {
		this.#things = things;
		this.#ready = this.#dresser.use(kit, solids);
		this.#undress();
	}

	#undress() {
		for (const slot of SLOTS) {
			this.#asks[slot]++;
			this.#strip(slot);
		}
		this.#worn = {} as Kit;
	}

	async become({ id, skin }: Look) {
		const ask = ++this.#ask;
		const [base, over, eyes] = await Promise.all([canvasOf(skin.skin), skin.over ? canvasOf(skin.over) : null, skin.eyes ? canvasOf(skin.eyes) : null]);
		if (ask !== this.#ask) return;
		this.#undress();
		if (this.#body) this.#clear(this.#body);
		this.#parts.clear();
		this.#rest.clear();
		this.#mob = mobOf(id);
		const shape = shapeOf(id)!;
		const body = new Group();
		const flat = new MeshLambertMaterial({ map: crisp(base), alphaTest: 0.1, side: FrontSide });
		body.add(this.#grown('root', shape.root, shape.sheet, flat));
		const outer = shapeOf(`${id}_over`);
		if (over && outer) this.#cover(outer.root, outer.sheet, new MeshLambertMaterial({ map: crisp(over), alphaTest: 0.1, side: DoubleSide }), 'root', 0);
		if (eyes) this.#cover(shape.root, shape.sheet, new MeshBasicMaterial({ map: crisp(eyes), alphaTest: 0.1, transparent: true }), 'root', 0.06);
		body.rotation.x = Math.PI;
		body.position.y = FEET;
		const lift = new Group();
		lift.add(body);
		this.#body = lift;
		this.#stand.add(lift);
		this.#pose();
		this.grow(this.#size, true);
	}

	#mesh(part: Part, sheet: number[], material: MeshLambertMaterial | MeshBasicMaterial): Mesh {
		const [width, height] = sheet;
		const mesh = new Mesh(snug(geometryOf(partQuads(part, { width, height }), () => null), width, height), material);
		mesh.userData = { own: true };
		return mesh;
	}

	#grown(name: string, part: Part, sheet: number[], material: MeshLambertMaterial): Group {
		const group = new Group();
		const [x = 0, y = 0, z = 0] = part.at ?? [];
		const [rx = 0, ry = 0, rz = 0] = part.turn ?? [];
		group.position.set(x, y, z);
		group.rotation.set(rx, ry, rz, 'ZYX');
		if (part.scale) group.scale.setScalar(part.scale);
		if (name === 'root' && part.scale) group.position.y = FEET * (1 - part.scale);
		this.#parts.set(name, group);
		this.#rest.set(name, [rx, ry, rz]);
		if (part.boxes) group.add(this.#mesh(part, sheet, material));
		for (const [kid, piece] of Object.entries(part.kids ?? {})) group.add(this.#grown(kid, piece, sheet, material));
		return group;
	}

	#cover(part: Part, sheet: number[], material: MeshLambertMaterial | MeshBasicMaterial, name: string, grow: number) {
		const host = this.#parts.get(name);
		if (host && part.boxes) host.add(this.#mesh(grow ? { boxes: part.boxes.map((b) => b.map((x, i) => (i === 8 ? x + grow : x))) } : part, sheet, material));
		for (const [kid, piece] of Object.entries(part.kids ?? {})) this.#cover(piece, sheet, material, kid, grow);
	}

	async wear(kit: Kit) {
		await this.#ready;
		await Promise.all(SLOTS.map((slot) => (samePiece(this.#worn[slot] ?? null, kit[slot]) ? undefined : this.#put(slot, kit[slot]))));
	}

	async #put(slot: Slot, piece: Piece | null) {
		const ask = ++this.#asks[slot];
		this.#worn[slot] = piece;
		const made = piece ? await this.#make(slot, piece) : [];
		if (ask !== this.#asks[slot]) return;
		this.#strip(slot);
		for (const [place, thing] of made) {
			const host = this.#parts.get(place);
			if (!host) continue;
			host.add(thing);
			this.#added[slot].push(thing);
		}
		this.#pose();
	}

	async #make(slot: Slot, piece: Piece): Promise<[string, Object3D][]> {
		const thing = this.#things.get(piece.id);
		if (!thing || piece.id === 'elytra') return [];
		if (slot === 'hand' || slot === 'off') return [[slot === 'hand' ? 'right_arm' : 'left_arm', await this.#dresser.held(slot === 'hand', thing, piece, PLAIN)]];
		const worn = await this.#dresser.armor(slot, piece, coatQuads);
		if (worn) return worn.map(({ limb, body }) => [LIMBS[limb], body]);
		if (slot !== 'head') return [];
		const hat = new Group();
		hat.rotation.x = Math.PI;
		hat.add(await this.#dresser.hat(thing, piece));
		return [['head', hat]];
	}

	#clear(root: Object3D) {
		root.removeFromParent();
		root.traverse((o) => {
			if (!(o instanceof Mesh)) return;
			o.geometry.dispose();
			if (o.userData.own) (o.material as MeshLambertMaterial).map?.dispose();
			if (o.userData.own || o.userData.gleam) (o.material as MeshLambertMaterial).dispose();
		});
	}

	#strip(slot: Slot) {
		for (const old of this.#added[slot]) this.#clear(old);
		this.#added[slot] = [];
	}

	grow(size: number, now = false) {
		this.#size = size;
		if (now || this.still || !this.#shown) this.#shown = size;
		const tall = this.#mob.tall * PIXELS * size;
		const wide = Math.max(8, (this.#mob.wide * PIXELS * size) / 2);
		const long = Math.max(10, (this.#mob.long * PIXELS * size) / 2);
		const high = Math.max(PLAYER_TALL + 6, tall);
		this.#player.position.x = -wide - 13;
		this.#player.position.z = Math.max(13, long * 0.8);
		this.#stretch(Math.max(72, 2 * Math.max(wide + 28, long + 10)));
		const far = Math.max(high * 2.35, (wide * 2 + 50) * 1.9) + long;
		this.near = 40;
		this.far = Math.max(190, far * 1.7);
		this.face({ ...HOME, far, at: new Vector3(-6.5, high * 0.46, 0) });
	}

	home() {
		this.grow(this.#size);
	}

	#pose() {
		const t = this.still ? 0 : this.#age;
		const sway = Math.sin(t * 1.7);
		const lift = Math.cos(t * 1.15) * 0.04;
		const set = (name: string, x: number, y = 0, z = 0) => {
			const rest = this.#rest.get(name);
			if (rest) this.#parts.get(name)!.rotation.set(rest[0] + x, rest[1] + y, rest[2] + z, 'ZYX');
		};
		const { hand, off } = this.#worn;
		const { id } = this.#mob;
		const arms = this.#mob.stance;
		const bow = hand?.id === 'bow';
		const crossed = id === 'vindicator' && !hand && !off;
		for (const [name, on] of [['arms', crossed], ['left_arm', !crossed], ['right_arm', !crossed]] as const) {
			const part = id === 'vindicator' ? this.#parts.get(name) : null;
			if (part) part.visible = on;
		}
		set('head', sway * 0.03, Math.sin(t * 0.6) * 0.12);
		if (bow) {
			set('right_arm', -1.55 + lift, -0.12);
			set('left_arm', -1.55 + lift, 0.5);
		} else if (arms === 'reach') {
			set('right_arm', -1.45 + lift, -0.08, 0.05);
			set('left_arm', -1.45 - lift, 0.08, -0.05);
		} else if (arms === 'swing') {
			set('right_arm', (hand ? -1.25 : -0.15) + lift * 2, 0, 0.08);
			set('left_arm', (off ? -0.4 : -0.05) - lift * 2, 0, -0.08);
		} else if (arms === 'hang') {
			set('right_arm', lift * 2, 0, 0.05);
			set('left_arm', -lift * 2, 0, -0.05);
		}
		set('mouth', 0.12 + (sway + 1) * 0.08);
		const { skin } = this.#player;
		skin.rightArm.rotation.set(lift, 0, -0.06);
		skin.leftArm.rotation.set(-lift, 0, 0.06);
	}

	protected override move(step: number) {
		this.#age += step;
		if (!this.still) this.#dresser.time.value += step;
		this.#shown += (this.#size - this.#shown) * (1 - Math.exp(-step * 9));
		this.#stand.scale.setScalar(this.#shown);
		this.#pose();
	}

	override dispose() {
		this.#skin?.dispose();
		this.#dresser.dispose();
		super.dispose();
	}
}
