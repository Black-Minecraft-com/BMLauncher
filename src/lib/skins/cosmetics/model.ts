import {
	AdditiveBlending,
	Box3,
	BufferAttribute,
	BufferGeometry,
	CanvasTexture,
	Euler,
	Group,
	Matrix4,
	Mesh,
	MeshBasicMaterial,
	MeshStandardMaterial,
	NearestFilter,
	Texture,
	TextureLoader,
	Vector3,
	type Object3D
} from 'three';
import type { PlayerObject } from 'skinview3d';
import { localPictureUrl, pictureUrl, type BoneJson, type Channel, type Clip, type Cosmetic, type CubeJson, type Frame, type Slot, type Vec3 } from './catalog';
import { BendySleeve, sleeveCuts } from './bendySleeve';
import { repaint } from './dye';
import { HairDrive } from './hairDrive';
import { BODY, type Bounds } from '../fit';
import { rootOf } from '../joints';
import type { Point } from '../silhouette';
import { Sparks } from './sparks';
import { Steam, isVent } from './steam';

const FLOOR = 24;
const AURA_REACH = 12;
const RAD = Math.PI / 180;

const ANCHORS: Record<string, { rest: Vec3; offset: Vec3 }> = {
	head: { rest: [0, 0, 0], offset: [0, 0, 0] },
	body: { rest: [0, 0, 0], offset: [0, 6, 0] },
	rightArm: { rest: [-5, 2, 0], offset: [0, 0, 0] },
	leftArm: { rest: [5, 2, 0], offset: [0, 0, 0] },
	rightLeg: { rest: [-1.9, 12, 0], offset: [0, 0, 0] },
	leftLeg: { rest: [1.9, 12, 0], offset: [0, 0, 0] }
};

const javaPoint = ([x, y, z]: Vec3): Vec3 => [x, FLOOR - y, z];

type BendLimb = 'rightArm' | 'leftArm' | 'rightLeg' | 'leftLeg';

const KNEES: Record<BendLimb, number> = { rightArm: 18, leftArm: 18, rightLeg: 6, leftLeg: 6 };

const isBendLimb = (name: string): name is BendLimb => name in KNEES;

type Bend = { limb: BendLimb; group: Group; sleeve: BendySleeve };

const bendInto = new Matrix4();
const bendBack = new Matrix4();

type Buffers = { position: number[]; normal: number[]; uv: number[]; index: number[] };

function addFace(out: Buffers, turn: Matrix4, [u0, v0, u1, v1]: number[], size: [number, number], normal: Vec3, corners: Vec3[]) {
	if (u0 === u1 || v0 === v1) return;
	const at = out.position.length / 3;
	const n = new Vector3(...normal).transformDirection(turn);
	const uvs = [u1, v0, u0, v0, u0, v1, u1, v1];
	corners.forEach((corner, i) => {
		const p = new Vector3(...corner).applyMatrix4(turn);
		out.position.push(p.x, p.y, p.z);
		out.normal.push(n.x, n.y, n.z);
		out.uv.push(uvs[i * 2] / size[0], uvs[i * 2 + 1] / size[1]);
	});
	out.index.push(at, at + 1, at + 2, at, at + 2, at + 3);
}

type Cut = [number, number];

function addCube(out: Buffers, cube: CubeJson, bonePivot: Vec3, size: [number, number], cut: Cut | null) {
	const { origin, inflate = 0 } = cube;
	const [w, h, d] = cube.size;
	const low = origin[1];
	const high = low + h;
	let [from, to] = [low, high];
	if (cut) {
		if (cube.rotation) {
			const middle = low + h / 2;
			if (middle < cut[0] || middle >= cut[1]) return;
		} else {
			from = Math.max(low, cut[0]);
			to = Math.min(high, cut[1]);
			if (to <= from) return;
		}
	}
	const [x0, x1] = [origin[0] - inflate, origin[0] + w + inflate];
	const [y0, y1] = [FLOOR - to - (to === high ? inflate : 0), FLOOR - from + (from === low ? inflate : 0)];
	const [z0, z1] = [origin[2] - inflate, origin[2] + d + inflate];
	const [sideTop, sideBottom] = [high - to, high - from];
	const turn = new Matrix4();
	if (cube.rotation) {
		const pivot = javaPoint(cube.pivot ?? [0, 0, 0]);
		const [rx, ry, rz] = cube.rotation;
		turn
			.makeTranslation(...pivot)
			.multiply(new Matrix4().makeRotationFromEuler(new Euler(rx * RAD, ry * RAD, rz * RAD, 'ZYX')))
			.multiply(new Matrix4().makeTranslation(-pivot[0], -pivot[1], -pivot[2]));
	}
	turn.premultiply(new Matrix4().makeTranslation(-bonePivot[0], -bonePivot[1], -bonePivot[2]));
	const [u, v] = cube.uv;
	const face = (uv: number[], normal: Vec3, ...corners: Vec3[]) => addFace(out, turn, uv, size, normal, corners);
	const [s0, s1] = [v + d + sideTop, v + d + sideBottom];
	if (to === high) face([u + d, v, u + d + w, v + d], [0, -1, 0], [x1, y0, z1], [x0, y0, z1], [x0, y0, z0], [x1, y0, z0]);
	if (from === low) face([u + d + w, v + d, u + d + w + w, v], [0, 1, 0], [x1, y1, z0], [x0, y1, z0], [x0, y1, z1], [x1, y1, z1]);
	face([u, s0, u + d, s1], [-1, 0, 0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
	face([u + d, s0, u + d + w, s1], [0, 0, -1], [x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]);
	face([u + d + w, s0, u + d + w + d, s1], [1, 0, 0], [x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]);
	face([u + d + w + d, s0, u + (d + w) * 2, s1], [0, 0, 1], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
}

function buildGeometry(bone: BoneJson, size: [number, number], cuts: Cut[] | null = null): BufferGeometry | null {
	if (!bone.cubes?.length) return null;
	const out: Buffers = { position: [], normal: [], uv: [], index: [] };
	const pivot = javaPoint(bone.pivot);
	for (const cube of bone.cubes) for (const cut of cuts ?? [null]) addCube(out, cube, pivot, size, cut);
	if (!out.index.length) return null;
	const geometry = new BufferGeometry();
	geometry.setAttribute('position', new BufferAttribute(new Float32Array(out.position), 3));
	geometry.setAttribute('normal', new BufferAttribute(new Float32Array(out.normal), 3));
	geometry.setAttribute('uv', new BufferAttribute(new Float32Array(out.uv), 2));
	geometry.setIndex(out.index);
	return geometry;
}

export function sample(frames: Frame[], time: number): Vec3 {
	let next = 0;
	while (next < frames.length && frames[next].time <= time) next++;
	if (next === 0) return frames[0].value;
	const a = frames[next - 1];
	const b = frames[next];
	if (!b) return a.value;
	const t = (time - a.time) / (b.time - a.time);
	const axis = (i: 0 | 1 | 2) => {
		const [p1, p2] = [a.value[i], b.value[i]];
		if (!a.smooth && !b.smooth) return p1 + (p2 - p1) * t;
		const p0 = (frames[next - 2] ?? a).value[i];
		const p3 = (frames[next + 1] ?? b).value[i];
		return 0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t * t * t);
	};
	return [axis(0), axis(1), axis(2)];
}

type Joint = { group: Group; offset: Vec3; turn: Vec3; pose: Record<Channel, Vec3> };

const pictures = new Map<string, Promise<Texture>>();

function loadPicture(url: string, fallback: string): Promise<Texture> {
	let hit = pictures.get(url);
	if (!hit) {
		const loader = new TextureLoader();
		hit = loader.loadAsync(url).catch((e) => (fallback === url ? Promise.reject(e) : loader.loadAsync(fallback)));
		hit.catch(() => pictures.delete(url));
		pictures.set(url, hit);
	}
	return hit;
}

export function warmPictures(items: Cosmetic[]) {
	for (const item of items) {
		if (!item.model) continue;
		void loadPicture(pictureUrl(item, 'texture'), localPictureUrl(item, 'texture')).catch(() => undefined);
		if (item.glow) void loadPicture(pictureUrl(item, 'glow'), localPictureUrl(item, 'glow')).catch(() => undefined);
	}
}

async function paintedPicture(url: string, fallback: string, { dye, ticker, inscription }: Cosmetic, glow: boolean): Promise<Texture> {
	const plain = (await loadPicture(url, fallback)).image as HTMLImageElement;
	const image = ticker && inscription ? inscription.ticker.draw(plain, ticker, inscription.frames, inscription.text, glow) : plain;
	if (!dye && image instanceof HTMLCanvasElement) return new CanvasTexture(image);
	const canvas = document.createElement('canvas');
	canvas.width = image.width;
	canvas.height = image.height;
	const ctx = canvas.getContext('2d', { willReadFrequently: true });
	if (!ctx) throw new Error('canvas');
	ctx.drawImage(image, 0, 0);
	const data = ctx.getImageData(0, 0, canvas.width, canvas.height);
	if (dye) repaint(data.data, dye, glow);
	ctx.putImageData(data, 0, 0);
	return new CanvasTexture(canvas);
}

async function filmOf(url: string, fallback: string, item: Cosmetic, glow: boolean): Promise<Texture> {
	const texture = item.dye || item.inscription ? await paintedPicture(url, fallback, item, glow) : (await loadPicture(url, fallback)).clone();
	texture.flipY = false;
	texture.generateMipmaps = false;
	texture.magFilter = NearestFilter;
	texture.minFilter = NearestFilter;
	texture.repeat.set(1, 1 / (item.frames ?? 1));
	texture.needsUpdate = true;
	return texture;
}

export type Motion = { walk: number; air: number };

export class WornItem {
	private readonly joints = new Map<string, Joint>();
	private readonly roots: Group[] = [];
	private readonly geometries: BufferGeometry[] = [];
	private readonly sparks: Sparks | null;
	private films: Texture[] = [];
	private materials: (MeshStandardMaterial | MeshBasicMaterial)[] = [];
	private gone = false;
	private raised = 0;
	private crown: Group[] = [];
	private steam: Steam | null = null;
	private hair: HairDrive | null = null;
	private bends: Bend[] = [];
	private player: PlayerObject | null = null;

	constructor(readonly item: Cosmetic) {
		this.sparks = item.aura || item.effect?.particle ? new Sparks(item) : null;
	}

	async attach(player: PlayerObject): Promise<void> {
		const { item } = this;
		this.player = player;
		if (item.model) {
			const [base, glow] = await Promise.all([
				filmOf(pictureUrl(item, 'texture'), localPictureUrl(item, 'texture'), item, false),
				item.glow ? filmOf(pictureUrl(item, 'glow'), localPictureUrl(item, 'glow'), item, true) : Promise.resolve(null)
			]);
			this.films = glow ? [base, glow] : [base];
			if (this.gone) return this.dispose();
			this.build(player, item.model, base, glow);
			if (item.strands?.length) this.hair = new HairDrive(item.strands);
			const vents = [...this.joints].filter(([name]) => isVent(name)).map(([, joint]) => joint.group);
			if (vents.length) {
				this.steam = new Steam(vents);
				player.add(this.steam.group);
			}
		}
		if (!this.sparks) return;
		if (item.effect && item.model) {
			this.update(0, 0, { walk: 0, air: 0 });
			this.sparks.around(this.box(player));
		}
		player.add(this.sparks.group);
	}

	private build(player: PlayerObject, model: NonNullable<Cosmetic['model']>, base: Texture, glow: Texture | null) {
		const skin = new MeshStandardMaterial({ map: base, alphaTest: 0.1 });
		const light = glow
			? new MeshBasicMaterial({ map: glow, blending: AdditiveBlending, transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1 })
			: null;
		this.materials = light ? [skin, light] : [skin];
		const pivots = new Map(model.bones.map((bone) => [bone.name, javaPoint(bone.pivot)]));
		const parents = new Map(model.bones.map((bone) => [bone.name, bone.parent]));
		const limbOf = (name: string): BendLimb | null => {
			let at: string | undefined = name;
			while (at && parents.get(at)) at = parents.get(at);
			return at && isBendLimb(at) ? at : null;
		};
		for (const bone of model.bones) {
			const pivot = javaPoint(bone.pivot);
			const anchor = ANCHORS[bone.name];
			const from = bone.parent ? (pivots.get(bone.parent) ?? pivot) : (anchor?.rest ?? [0, 0, 0]);
			const group = new Group();
			group.rotation.order = 'ZYX';
			const limb = limbOf(bone.name);
			const geometry = buildGeometry(bone, model.size, limb && sleeveCuts(KNEES[limb]));
			if (geometry) {
				this.geometries.push(geometry);
				group.add(new Mesh(geometry, skin));
				if (light) {
					const shine = new Mesh(geometry, light);
					shine.raycast = () => undefined;
					shine.renderOrder = 2;
					shine.userData.bloom = true;
					group.add(shine);
				}
				if (limb) this.bends.push({ limb, group, sleeve: new BendySleeve(geometry) });
			}
			this.joints.set(bone.name, {
				group,
				offset: [pivot[0] - from[0], pivot[1] - from[1], pivot[2] - from[2]],
				turn: bone.rotation ?? [0, 0, 0],
				pose: { rotation: [0, 0, 0], position: [0, 0, 0], scale: [1, 1, 1] }
			});
			const parent = bone.parent && this.joints.get(bone.parent);
			if (parent) {
				parent.group.add(group);
				continue;
			}
			const flip = new Group();
			flip.rotation.x = Math.PI;
			flip.add(group);
			if (anchor) {
				flip.position.set(...anchor.offset);
				if (bone.name === 'head') {
					this.crown.push(flip);
					flip.position.y += this.raised;
				}
				player.skin[bone.name as 'head' | 'body' | 'rightArm' | 'leftArm' | 'rightLeg' | 'leftLeg'].add(flip);
			} else player.skin.add(flip);
			this.roots.push(flip);
		}
	}

	bounds(player: PlayerObject, withAura = true): Bounds | null {
		const box = this.box(player);
		let found: Bounds | null = null;
		if (!box.isEmpty()) {
			const { min, max } = box;
			const reach = Math.max(...[min.x, max.x].flatMap((x) => [min.z, max.z].map((z) => Math.hypot(x, z))));
			found = { reach, low: min.y, high: max.y };
		}
		if (!this.sparks || !withAura) return found;
		const aura: Bounds = { reach: AURA_REACH, low: BODY.low - 2, high: BODY.high + 4 };
		return found ? { reach: Math.max(found.reach, aura.reach), low: Math.min(found.low, aura.low), high: Math.max(found.high, aura.high) } : aura;
	}

	top(player: PlayerObject): number {
		const box = this.box(player);
		return box.isEmpty() ? 0 : box.max.y;
	}

	corners(player: PlayerObject): Point[] {
		return this.parts(player).flatMap(({ min, max }) =>
			[min.x, max.x].flatMap((x) => [min.y, max.y].flatMap((y) => [min.z, max.z].map((z): Point => [x, y, z])))
		);
	}

	private box(player: PlayerObject): Box3 {
		return this.parts(player).reduce((all, part) => all.union(part), new Box3());
	}

	private parts(player: PlayerObject): Box3[] {
		const parts: Box3[] = [];
		const local = new Matrix4();
		player.updateWorldMatrix(true, true);
		const inverse = player.matrixWorld.clone().invert();
		for (const { group } of this.joints.values()) {
			for (const child of group.children) {
				if (!(child instanceof Mesh)) continue;
				const geometry = child.geometry as BufferGeometry;
				geometry.computeBoundingBox();
				if (geometry.boundingBox) parts.push(geometry.boundingBox.clone().applyMatrix4(local.multiplyMatrices(inverse, child.matrixWorld)));
			}
		}
		return parts;
	}

	raise(height: number) {
		for (const root of this.crown) root.position.y += height - this.raised;
		this.raised = height;
	}

	giveWay(worn: (slot: Slot) => boolean) {
		for (const [slot, bones] of Object.entries(this.item.yields ?? {})) {
			const away = worn(slot as Slot);
			for (const bone of bones ?? []) {
				const joint = this.joints.get(bone);
				if (joint) joint.group.visible = !away;
			}
		}
	}

	private fit() {
		const slim = this.player?.skin.modelType === 'slim';
		for (const arm of ['wide', 'slim']) {
			const joint = this.joints.get(arm);
			if (joint) joint.group.visible = (arm === 'slim') === slim;
		}
	}

	show(visible: boolean) {
		for (const root of this.roots) root.visible = visible;
		if (this.sparks) this.sparks.group.visible = visible;
		if (this.steam) this.steam.group.visible = visible;
	}

	update(seconds: number, dt: number, { walk, air }: Motion) {
		const { item } = this;
		this.fit();
		const frames = item.frames ?? 1;
		if (frames > 1) {
			const frame = Math.floor(seconds * (item.fps ?? 12)) % (item.clock?.day ?? frames);
			for (const film of this.films) film.offset.y = frame / frames;
		}
		for (const { pose } of this.joints.values()) {
			pose.rotation.fill(0);
			pose.position.fill(0);
			pose.scale.fill(1);
		}
		if (this.hair && this.player) this.comb(this.hair, this.player, dt);
		else {
			const lifted = item.clips.air ? air : 0;
			this.play(item.clips.idle, seconds, 1 - lifted);
			this.play(item.clips.air, seconds, lifted);
			this.play(item.clips.walk, seconds, walk * (1 - lifted));
		}
		for (const { group, offset, turn, pose } of this.joints.values()) {
			group.position.set(offset[0] + pose.position[0], offset[1] - pose.position[1], offset[2] + pose.position[2]);
			group.rotation.set((turn[0] + pose.rotation[0]) * RAD, (turn[1] + pose.rotation[1]) * RAD, (turn[2] + pose.rotation[2]) * RAD, 'ZYX');
			group.scale.set(...pose.scale);
		}
		this.bend();
		this.sparks?.update(dt, air);
		this.steam?.update(dt, walk, air);
	}

	private comb(hair: HairDrive, player: PlayerObject, dt: number) {
		hair.update(player, dt, (bone, x, y, z) => {
			const pose = this.joints.get(bone)?.pose.rotation;
			if (pose) [pose[0], pose[1], pose[2]] = [x, y, z];
		});
	}

	private bend() {
		const skin = this.player?.skin;
		if (!skin) return;
		for (const { limb, group, sleeve } of this.bends) {
			const part = skin[limb];
			const pivot = part.innerLayer.parent;
			const knee = pivot?.children.find((child) => child.name === 'bend');
			bendInto.identity();
			let at: Object3D | null = group;
			for (; at && at !== part; at = at.parent) {
				at.updateMatrix();
				bendInto.premultiply(at.matrix);
			}
			if (!pivot || !knee || at !== part) continue;
			pivot.updateMatrix();
			sleeve.bend(knee.rotation.x, knee.rotation.z, rootOf(skin, limb), bendInto.premultiply(bendBack.copy(pivot.matrix).invert()));
		}
	}

	private play(clip: Clip | undefined, seconds: number, weight: number) {
		if (!clip || weight <= 0.001) return;
		const time = seconds % clip.length;
		for (const [name, channels] of Object.entries(clip.bones)) {
			const joint = this.joints.get(name);
			if (!joint) continue;
			for (const [channel, frames] of Object.entries(channels) as [Channel, Frame[]][]) {
				const value = sample(frames, time);
				const pose = joint.pose[channel];
				for (let i = 0; i < 3; i++) {
					if (channel === 'scale') pose[i] *= 1 + (value[i] - 1) * weight;
					else pose[i] += value[i] * weight;
				}
			}
		}
	}

	dispose() {
		this.gone = true;
		this.sparks?.dispose();
		this.steam?.dispose();
		for (const root of this.roots) root.removeFromParent();
		for (const thing of [...this.geometries, ...this.materials, ...this.films]) thing.dispose();
	}
}
