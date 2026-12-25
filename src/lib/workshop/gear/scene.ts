import { PlayerObject } from 'skinview3d';
import { BoxGeometry, DoubleSide, Group, Matrix4, Mesh, MeshLambertMaterial, Vector3, type MeshStandardMaterial, type Object3D, type Texture } from 'three';
import type { Variant } from '../../skins/api.ts';
import { SIDE } from '../../skins/draw/layout.ts';
import type { Pixels } from '../../skins/draw/paint.ts';
import { fromOld } from '../../skins/draw/prepare.ts';
import type { Gui } from '../recipes/api.ts';
import { geometryOf } from '../recipes/shape.ts';
import { posed, type Solids } from '../recipes/solid.ts';
import { Stand, type View } from '../stand.ts';
import type { GearKit, GearThing } from './api.ts';
import { samePiece, SLOTS, type Kit, type Piece, type Slot } from './design.ts';
import { crisp, gleaming, gleamOf, type Gleam, type Glow } from './shine.ts';
import { coatOf, shellQuads, shellsOf, snug } from './tailor.ts';

const SIZE = 1.22;
const ASIDE = 0.1;
const FEET = 16 * SIZE;
const HOME: View = { yaw: 0.45, pitch: 0.16, far: 116, at: new Vector3(0, 22.5, 0) };
const CLOSE: Record<Slot, Partial<View>> = {
	head: { yaw: 0.45, pitch: 0.2, far: 66, at: new Vector3(0, 35, 0) },
	chest: { yaw: 0.4, pitch: 0.12, far: 78, at: new Vector3(0, 27, 0) },
	legs: { yaw: 0.4, pitch: 0.1, far: 74, at: new Vector3(0, 15, 0) },
	feet: { yaw: 0.5, pitch: 0.2, far: 66, at: new Vector3(0, 7, 0) },
	hand: { yaw: -0.75, pitch: 0.12, far: 86, at: new Vector3(-3, 23, 4) },
	off: { yaw: 0.85, pitch: 0.12, far: 86, at: new Vector3(3, 23, 4) }
};
const WINGS: Partial<View> = { yaw: Math.PI - 0.5, pitch: 0.15, far: 96, at: new Vector3(0, 24, 0) };
const FLIP = new Matrix4().makeScale(1, -1, -1);
const HAND_TOOL: Gui = { rotation: [0, -90, 55], translation: [0, 4, 0.5], scale: [0.85, 0.85, 0.85] };
const RAISED = 0.314;
const HAT = 1.1875;
const PUMPKIN = 0.625;
const ITEM_GLINT = [0.125, 0.125, 0.8] as const;
const ARMOR_GLINT = [0.4, 0.2, 1.7] as const;
const OLD_ARMOR_GLINT = [0.4, 0.2, 0.55] as const;
const BODY_GLINT = [0.5, 0.5, 0.8] as const;

const mirrored = (gui: Gui): Gui => {
	const [x = 0, y = 0, z = 0] = gui?.rotation ?? [];
	const [tx = 0, ty = 0, tz = 0] = gui?.translation ?? [];
	return { rotation: [x, -y, -z], translation: [-tx, ty, tz], scale: gui?.scale };
};

function inHand(right: boolean, gui: Gui): Matrix4 {
	const arm = new Matrix4()
		.makeRotationX(-Math.PI / 2)
		.multiply(new Matrix4().makeRotationY(Math.PI))
		.multiply(new Matrix4().makeTranslation(right ? 1 : -1, 2, -10));
	return FLIP.clone().multiply(arm).multiply(posed(gui));
}

function square(image: HTMLImageElement): HTMLCanvasElement {
	const canvas = document.createElement('canvas');
	canvas.width = canvas.height = SIDE;
	const pen = canvas.getContext('2d', { willReadFrequently: true })!;
	pen.imageSmoothingEnabled = false;
	const old = image.height * 2 === image.width;
	pen.drawImage(image, 0, 0, SIDE, old ? SIDE / 2 : SIDE);
	if (old) pen.putImageData(new ImageData(fromOld(pen.getImageData(0, 0, SIDE, SIDE).data as Pixels), SIDE, SIDE), 0, 0);
	return canvas;
}

const snugged = new WeakSet<object>();

type Shelf = { get(id: string): GearThing | undefined };

export class GearScene extends Stand {
	#player = new PlayerObject();
	#kit: GearKit | null = null;
	#solids: Solids | null = null;
	#things: Shelf = new Map();
	#worn = {} as Kit;
	#coats: Record<Slot, Group> = Object.fromEntries(SLOTS.map((slot) => [slot, new Group()])) as Record<Slot, Group>;
	#asks: Record<Slot, number> = Object.fromEntries(SLOTS.map((slot) => [slot, 0])) as Record<Slot, number>;
	#gleams: { item: Gleam | null; armor: Gleam | null } = { item: null, armor: null };
	#armorGlow: Glow = ARMOR_GLINT;
	#time = { value: 0 };
	#age = 0;
	#ready: Promise<void> = Promise.resolve();
	#skin: Texture | null = null;
	#wings: Texture | null = null;

	constructor(canvas: HTMLCanvasElement, still: boolean) {
		super(canvas, still, HOME);
		const { skin, cape, ears, elytra } = this.#player;
		cape.visible = ears.visible = elytra.visible = false;
		skin.visible = false;
		this.#player.scale.setScalar(SIZE);
		this.#player.position.y = FEET;
		skin.rightArm.add(this.#coats.hand);
		skin.leftArm.add(this.#coats.off);
		this.scene.add(this.#player);
		this.#pose();
	}

	override resize(width: number, height: number) {
		if (width > 0 && height > 0) this.eye.setViewOffset(width, height, -width * ASIDE, 0, width, height);
		super.resize(width, height);
	}

	home() {
		this.face(HOME);
	}

	look(slot: Slot) {
		const wings = slot === 'chest' && this.#worn.chest?.id === 'elytra';
		this.face({ ...HOME, ...(wings ? WINGS : CLOSE[slot]) });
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
		skin.traverse((o) => {
			if (!(o instanceof Mesh) || !(o.geometry instanceof BoxGeometry) || snugged.has(o.geometry.getAttribute('uv'))) return;
			snug(o.geometry, SIDE, SIDE);
			snugged.add(o.geometry.getAttribute('uv'));
		});
		skin.visible = true;
	}

	use(kit: GearKit, solids: Solids, things: Shelf) {
		this.#kit = kit;
		this.#solids = solids;
		this.#things = things;
		for (const slot of SLOTS) this.#strip(slot);
		this.#worn = {} as Kit;
		this.#ready = this.#prepare(kit, solids);
	}

	async #prepare(kit: GearKit, solids: Solids) {
		const load = async (name: string | null) => (name ? await solids.skin(name) : null);
		const [item, armor, wings] = await Promise.all([load(kit.shine.item), load(kit.shine.armor), load(kit.wings)]);
		if (kit !== this.#kit) return;
		this.#gleams = { item: item && gleamOf(item, this.#time), armor: armor && gleamOf(armor, this.#time) };
		this.#armorGlow = kit.shine.armor === kit.shine.item ? OLD_ARMOR_GLINT : ARMOR_GLINT;
		this.#wings?.dispose();
		this.#wings = wings && crisp(wings, true);
	}

	async show(kit: Kit) {
		await this.#ready;
		await Promise.all(SLOTS.map((slot) => (samePiece(this.#worn[slot] ?? null, kit[slot]) ? undefined : this.#wear(slot, kit[slot]))));
	}

	async #wear(slot: Slot, piece: Piece | null) {
		const ask = ++this.#asks[slot];
		this.#worn[slot] = piece;
		const made = piece ? await this.#make(slot, piece) : [];
		if (ask !== this.#asks[slot]) return;
		this.#strip(slot);
		for (const [place, thing] of made) {
			place.add(thing);
			this.#added[slot].push(thing);
		}
		if (slot === 'chest') this.#fly(piece);
		this.#pose();
	}

	#added: Record<Slot, Object3D[]> = Object.fromEntries(SLOTS.map((slot) => [slot, []])) as unknown as Record<Slot, Object3D[]>;

	#strip(slot: Slot) {
		for (const old of this.#added[slot]) {
			old.removeFromParent();
			old.traverse((o) => {
				if (!(o instanceof Mesh)) return;
				o.geometry.dispose();
				if (o.userData.own) (o.material as MeshLambertMaterial).map?.dispose();
				if (o.userData.own || o.userData.gleam) (o.material as MeshLambertMaterial).dispose();
			});
		}
		this.#added[slot] = [];
	}

	#fly(piece: Piece | null) {
		const { elytra } = this.#player;
		elytra.visible = piece?.id === 'elytra' && !!this.#wings;
		if (!elytra.visible) return;
		elytra.map = this.#wings;
		const { armor } = this.#gleams;
		if (!armor || !Object.keys(piece!.charms).length) return;
		for (const wing of [elytra.leftWing, elytra.rightWing]) {
			const mesh = wing.children[0] as Mesh;
			const over = this.#gleamOver(mesh, (mesh.material as MeshStandardMaterial).map!, armor, this.#armorGlow);
			wing.add(over);
			this.#added.chest.push(over);
		}
	}

	#gleamOver(mesh: Mesh, base: Texture, gleam: Gleam, glow: Glow): Mesh {
		const over = gleaming(mesh, base, gleam, glow);
		over.userData = { gleam: true };
		return over;
	}

	async #make(slot: Slot, piece: Piece): Promise<[Object3D, Object3D][]> {
		const thing = this.#things.get(piece.id);
		if (!this.#kit || !this.#solids || !thing || piece.id === 'elytra') return [];
		if (slot === 'hand' || slot === 'off') return [[this.#coats[slot], await this.#held(slot === 'hand', thing, piece)]];
		const coat = await coatOf(this.#kit, (name) => this.#solids!.skin(name), slot, piece);
		if (!coat) return slot === 'head' ? [[this.#player.skin.head, await this.#hat(thing, piece)]] : [];
		return shellsOf(slot).map((shell) => {
			const map = crisp(coat);
			const material = new MeshLambertMaterial({ map, side: DoubleSide, alphaTest: 0.1 });
			const mesh = new Mesh(snug(geometryOf(shellQuads(shell), () => null), 64, 32), material);
			mesh.userData = { own: true };
			const out = new Group();
			out.add(mesh);
			if (Object.keys(piece.charms).length && this.#gleams.armor) out.add(this.#gleamOver(mesh, map, this.#gleams.armor, this.#armorGlow));
			const limb = this.#player.skin[shell.limb];
			if (shell.limb === 'body') out.position.y = 6;
			return [limb, out];
		});
	}

	async #built(thing: GearThing, held: boolean, piece: Piece): Promise<Group> {
		const parts = held && thing.held?.parts.length ? thing.held.parts : thing.parts;
		const { model } = await this.#solids!.build({ ...thing, parts, dye: piece.dye ? parseInt(piece.dye.slice(1), 16) : undefined });
		const { item } = this.#gleams;
		if (item && (Object.keys(piece.charms).length || piece.id === 'enchanted_book')) {
			const scale = parts.every((p) => p.kind === 'flat') ? ITEM_GLINT : BODY_GLINT;
			for (const mesh of model.children.flatMap((o) => (o instanceof Mesh ? [o] : o.children.filter((c): c is Mesh => c instanceof Mesh)))) {
				const map = (mesh.material as MeshLambertMaterial).map;
				if (map) mesh.parent!.add(this.#gleamOver(mesh, map, item, scale));
			}
		}
		return model;
	}

	async #held(right: boolean, thing: GearThing, piece: Piece): Promise<Object3D> {
		const model = await this.#built(thing, true, piece);
		const out = new Group();
		const gui = (right ? thing.held?.right : thing.held?.left) ?? HAND_TOOL;
		out.add(model);
		out.applyMatrix4(inHand(right, right ? gui : mirrored(gui)));
		return out;
	}

	async #hat(thing: GearThing, piece: Piece): Promise<Object3D> {
		const model = await this.#built(thing, false, piece);
		const out = new Group();
		out.add(model);
		if (thing.parts[0]?.kind === 'solid') {
			model.position.set(-8, -8, -8);
			out.scale.setScalar(PUMPKIN);
			out.rotation.y = Math.PI;
			out.position.y = 4;
		} else {
			model.position.set(-8, 0, -8);
			out.scale.setScalar(HAT);
		}
		return out;
	}

	#pose() {
		const { skin } = this.#player;
		const sway = this.still ? 0 : Math.sin(this.#age * 1.7);
		const lift = this.still ? 0 : Math.cos(this.#age * 1.15) * 0.03;
		skin.rightArm.rotation.x = (this.#worn.hand ? -RAISED : 0) + lift;
		skin.leftArm.rotation.x = (this.#worn.off ? -RAISED : 0) - lift;
		skin.rightArm.rotation.z = -0.06 - (sway + 1) * 0.02;
		skin.leftArm.rotation.z = 0.06 + (sway + 1) * 0.02;
		skin.head.rotation.x = sway * 0.015;
	}

	protected override move(step: number) {
		this.#age += step;
		if (!this.still) this.#time.value += step;
		this.#pose();
	}

	override dispose() {
		this.#skin?.dispose();
		this.#wings?.dispose();
		this.#gleams.item?.glint.dispose();
		this.#gleams.armor?.glint.dispose();
		super.dispose();
	}
}
