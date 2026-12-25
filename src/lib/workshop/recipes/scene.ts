import { Box3, Group, Mesh, MeshBasicMaterial, PlaneGeometry, Raycaster, Vector2, Vector3, type Object3D } from 'three';
import { Stand, type View } from '../stand.ts';
import type { Thing } from './api.ts';
import type { Oven, Station } from './design.ts';
import type { Solids } from './solid.ts';

const HOME: View = { yaw: 0.42, pitch: 0.56, far: 104, at: new Vector3(0, 22, 0) };
const TABLE = 1.6;
const TOP = 16 * TABLE;
const PITCH = 7.2;
const LAID = 0.38;
const PRIZE = 0.82;
const PRIZE_BLOCK = 0.6;
const PRIZE_AT = 15.5;
const RESULT = -1;
const LOW_TOPS: Record<string, number> = { stonecutter: 9, campfire: 7 };

const SPOTS: Record<Station, readonly [number, number][]> = {
	table: Array.from({ length: 9 }, (_, i) => [(i % 3) - 1, Math.floor(i / 3) - 1] as [number, number]),
	furnace: [[0, 0]],
	cutter: [[0, 0.75]],
	smith: [
		[-1, 0],
		[0, 0],
		[1, 0]
	]
};

export type Shown = { station: Station; block: string; hot: boolean; ids: readonly (string | null)[]; result: string | null };

export const BLOCKS: Record<Station, string> = { table: 'crafting_table', furnace: 'furnace', cutter: 'stonecutter', smith: 'smithing_table' };
export const OVEN_BLOCKS: Record<Oven, string> = { smelting: 'furnace', blasting: 'blast_furnace', smoking: 'smoker', campfire_cooking: 'campfire' };

type Pop = { group: Group; age: number; size: number };

export class RecipeScene extends Stand {
	#solids: Solids | null = null;
	#things: ReadonlyMap<string, Thing> = new Map();
	#models = new Map<string, Promise<Group>>();
	#table = new Group();
	#prize = new Group();
	#slots: { at: Group; id: string | null }[] = [];
	#pads: Mesh[] = [];
	#block = '';
	#result: string | null = null;
	#pops = new Set<Pop>();
	#ray = new Raycaster();
	#age = 0;
	#ask = 0;
	#station: Station | null = null;

	constructor(canvas: HTMLCanvasElement, still: boolean) {
		super(canvas, still, HOME);
		this.#prize.position.y = TOP + PRIZE_AT;
		this.scene.add(this.#table, this.#prize);
	}

	home() {
		this.face(HOME);
	}

	use(solids: Solids, things: ReadonlyMap<string, Thing>) {
		this.#solids = solids;
		this.#things = things;
		this.#models.clear();
		this.#pops.clear();
		this.#block = '';
		this.#result = null;
		this.#prize.clear();
		for (const slot of this.#slots) {
			slot.id = null;
			slot.at.clear();
		}
	}

	async #model(id: string, face?: [string, string]): Promise<Group> {
		const key = face ? `${id} ${face[1]}` : id;
		let made = this.#models.get(key);
		if (!made) {
			made = this.#make(id, face);
			this.#models.set(key, made);
		}
		return (await made).clone();
	}

	async #make(id: string, face?: [string, string]): Promise<Group> {
		const found = this.#things.get(id);
		if (!found || !this.#solids) return new Group();
const relit = (skins: Record<string, string>) => Object.fromEntries(Object.entries(skins).map(([side, skin]) => [side, face && skin === face[0] ? face[1] : skin]));
		const thing = face ? { ...found, parts: found.parts.map((p) => (p.kind === 'solid' ? { ...p, skins: relit(p.skins) } : p)) } : found;
		const { model, flat, flipped } = await this.#solids.build(thing);
		if (flipped) model.rotation.z = Math.PI;
		const size = new Box3().setFromObject(model);
		const middle = size.getCenter(new Vector3());
		const extent = size.getSize(new Vector3());
		const centred = new Group();
		model.position.sub(flat ? new Vector3(8, 8, 8) : middle);
		centred.add(model);
		const shrink = Math.min(1, 18 / Math.max(1, extent.x, extent.y, extent.z));
		centred.scale.setScalar(shrink);
		centred.userData = { flat, high: extent.y * shrink };
		const out = new Group();
		out.add(centred);
		out.userData = centred.userData;
		return out;
	}

	#lay(station: Station, block: string) {
		const top = ((LOW_TOPS[block] ?? 16) / 16) * TOP;
		if (station !== this.#station) {
			this.#station = station;
			for (const { at } of this.#slots) this.scene.remove(at);
			for (const pad of this.#pads) {
				this.scene.remove(pad);
				pad.geometry.dispose();
			}
			this.#slots = SPOTS[station].map(() => ({ at: new Group(), id: null }));
			this.#pads = this.#slots.map((_, i) => {
				const pad = new Mesh(new PlaneGeometry(PITCH * 0.94, PITCH * 0.94), new MeshBasicMaterial({ color: 0xffffff, transparent: true, opacity: 0, depthWrite: false }));
				pad.rotation.x = -Math.PI / 2;
				pad.userData.slot = i;
				return pad;
			});
			this.scene.add(...this.#slots.map((s) => s.at), ...this.#pads);
		}
		SPOTS[station].forEach(([x, z], i) => {
			this.#slots[i].at.position.set(x * PITCH, top, z * PITCH);
			this.#pads[i].position.set(x * PITCH, top + 0.08, z * PITCH);
		});
	}

	async show({ station, block, hot, ids, result }: Shown) {
		const ask = ++this.#ask;
		const changed = station !== this.#station || block !== this.#block.split(' ')[0];
		this.#lay(station, block);
		const look = `${block} ${hot}`;
		const front = `block/${block}_front_on`;
		const face = hot && this.#solids?.kit.pictures[front] ? ([`block/${block}_front`, front] as [string, string]) : undefined;
		const [table, prize, ...laid] = await Promise.all([this.#model(block, face), result ? this.#model(result) : null, ...ids.map((id) => (id ? this.#model(id) : null))]);
		if (ask !== this.#ask) return;
		if (this.#block !== look) {
			this.#block = look;
			this.#table.clear();
			table.position.y = (table.userData.high * TABLE) / 2;
			table.rotation.y = station === 'table' || station === 'smith' ? 0 : Math.PI;
			table.scale.setScalar(TABLE);
			this.#table.add(table);
			if (changed) this.#pop(this.#table, 1);
		}
		laid.forEach((model, i) => {
			const slot = this.#slots[i];
			if (slot.id === ids[i]) return;
			slot.id = ids[i];
			slot.at.clear();
			if (!model) return;
			if (model.userData.flat) {
				model.rotation.x = -Math.PI / 2;
				model.position.y = 0.6 * LAID;
			} else model.position.y = (model.userData.high * LAID) / 2 + 0.05;
			model.scale.setScalar(LAID);
			slot.at.add(model);
			this.#pop(slot.at, 1);
		});
		if (this.#result !== result) {
			this.#result = result;
			this.#prize.clear();
			if (prize) {
				prize.scale.setScalar(prize.userData.flat ? PRIZE : PRIZE_BLOCK);
				this.#prize.add(prize);
				this.#pop(this.#prize, 1);
			}
		}
	}

	#pop(group: Group, size: number) {
		if (this.still) return;
		for (const old of this.#pops) if (old.group === group) this.#pops.delete(old);
		this.#pops.add({ group, age: 0, size });
	}

	#hit(x: number, y: number): number | null {
		this.#ray.setFromCamera(new Vector2(x, y), this.eye);
		const [first] = this.#ray.intersectObjects<Object3D>([this.#prize, ...this.#pads, this.#table], true);
		if (!first) return null;
		if (typeof first.object.userData.slot === 'number') return first.object.userData.slot;
		let up: Object3D | null = first.object;
		while (up && up !== this.#prize) up = up.parent;
		return up ? RESULT : null;
	}

	point(x: number, y: number): boolean {
		const hit = this.#hit(x, y);
		this.#pads.forEach((pad, i) => ((pad.material as MeshBasicMaterial).opacity = i === hit ? 0.35 : 0));
		return hit !== null;
	}

	poke(x: number, y: number): number | 'result' | null {
		const hit = this.#hit(x, y);
		return hit === RESULT ? 'result' : hit;
	}

	protected override move(step: number) {
		this.#age += step;
		if (!this.still) {
			this.#prize.rotation.y = this.#age * 0.9;
			this.#prize.position.y = TOP + PRIZE_AT + Math.sin(this.#age * 1.9) * 0.8;
		}
		for (const pop of this.#pops) {
			pop.age = Math.min(1, pop.age + step * 4.5);
			const t = pop.age - 1;
			pop.group.scale.setScalar(pop.size * Math.max(0.05, 1 + 2.7 * t * t * t + 1.7 * t * t));
			if (pop.age === 1) this.#pops.delete(pop);
		}
	}
}
