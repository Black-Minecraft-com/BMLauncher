import { DoubleSide, Group, Matrix4, Mesh, MeshLambertMaterial, type Object3D, type Texture } from 'three';
import type { Gui } from '../recipes/api.ts';
import { geometryOf, type Quad } from '../recipes/shape.ts';
import { posed, type Solids } from '../recipes/solid.ts';
import type { GearKit, GearThing } from './api.ts';
import type { Piece, Slot } from './design.ts';
import { crisp, gleaming, gleamOf, type Gleam, type Glow } from './shine.ts';
import { coatOf, shellsOf, snug, type Limb, type Shell } from './tailor.ts';

export const FLIP = new Matrix4().makeScale(1, -1, -1);
const HAND_TOOL: Gui = { rotation: [0, -90, 55], translation: [0, 4, 0.5], scale: [0.85, 0.85, 0.85] };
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

function inHand(right: boolean, gui: Gui, turn: Matrix4): Matrix4 {
	const arm = new Matrix4()
		.makeRotationX(-Math.PI / 2)
		.multiply(new Matrix4().makeRotationY(Math.PI))
		.multiply(new Matrix4().makeTranslation(right ? 1 : -1, 2, -10));
	return turn.clone().multiply(arm).multiply(posed(gui));
}

export class Dresser {
	readonly time = { value: 0 };
	#kit: GearKit | null = null;
	#solids: Solids | null = null;
	#gleams: { item: Gleam | null; armor: Gleam | null } = { item: null, armor: null };
	#armorGlow: Glow = ARMOR_GLINT;

	async use(kit: GearKit, solids: Solids) {
		this.#kit = kit;
		this.#solids = solids;
		const load = async (name: string | null) => (name ? await solids.skin(name) : null);
		const [item, armor] = await Promise.all([load(kit.shine.item), load(kit.shine.armor)]);
		if (kit !== this.#kit) return;
		this.#gleams = { item: item && gleamOf(item, this.time), armor: armor && gleamOf(armor, this.time) };
		this.#armorGlow = kit.shine.armor === kit.shine.item ? OLD_ARMOR_GLINT : ARMOR_GLINT;
	}

	#gleamOver(mesh: Mesh, base: Texture, gleam: Gleam, glow: Glow): Mesh {
		const over = gleaming(mesh, base, gleam, glow);
		over.userData = { gleam: true };
		return over;
	}

	shineOver(mesh: Mesh, base: Texture): Mesh | null {
		const { armor } = this.#gleams;
		return armor && this.#gleamOver(mesh, base, armor, this.#armorGlow);
	}

	async armor(slot: Slot, piece: Piece, cut: (shell: Shell) => Quad[]): Promise<{ limb: Limb; body: Group }[] | null> {
		const coat = this.#kit && (await coatOf(this.#kit, (name) => this.#solids!.skin(name), slot, piece));
		if (!coat) return null;
		return shellsOf(slot).map((shell) => {
			const map = crisp(coat);
			const material = new MeshLambertMaterial({ map, side: DoubleSide, alphaTest: 0.1 });
			const mesh = new Mesh(snug(geometryOf(cut(shell), () => null), 64, 32), material);
			mesh.userData = { own: true };
			const body = new Group();
			body.add(mesh);
			const over = Object.keys(piece.charms).length ? this.shineOver(mesh, map) : null;
			if (over) body.add(over);
			return { limb: shell.limb, body };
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

	async held(right: boolean, thing: GearThing, piece: Piece, turn: Matrix4): Promise<Object3D> {
		const model = await this.#built(thing, true, piece);
		const out = new Group();
		const gui = (right ? thing.held?.right : thing.held?.left) ?? HAND_TOOL;
		out.add(model);
		out.applyMatrix4(inHand(right, right ? gui : mirrored(gui), turn));
		return out;
	}

	async hat(thing: GearThing, piece: Piece): Promise<Object3D> {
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

	dispose() {
		this.#gleams.item?.glint.dispose();
		this.#gleams.armor?.glint.dispose();
	}
}
